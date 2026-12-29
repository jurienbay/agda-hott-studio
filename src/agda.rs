use crate::goals::GoalSpan;
use crate::highlight::{style_for_aspects, DefinitionSite, HighlightSpan};
use crate::span::SpanRange;
use anyhow::{Context, Result};
use ratatui::style::Style;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::{ChildStdin, Command};
use tokio::sync::mpsc;

#[derive(Debug)]
pub enum GiveResult {
    Text(String),
    Keep,
    Paren,
}

#[derive(Debug)]
pub enum AgdaEvent {
    InteractionPoints(Vec<GoalSpan>),
    Highlighting {
        remove: bool,
        spans: Vec<HighlightSpan>,
    },
    GiveAction {
        goal_id: usize,
        result: GiveResult,
    },
    MakeCase {
        clauses: Vec<String>,
    },
    GoalInfo {
        goal_type: String,
        context: Vec<String>,
        boundaries: Vec<String>,
    },
    AllGoals(String),
    NormalForm(String),
    InferredType(String),
    HelperFunction(String),
    WhyInScope(String),
    SearchAboutResult(String),
    Error(String),
    Status(String),
    ProcessExited(String),
}

pub struct AgdaClient {
    stdin: ChildStdin,
    file_path: PathBuf,
}

impl AgdaClient {
    pub async fn spawn(
        file_path: impl AsRef<Path>,
        tx: mpsc::UnboundedSender<AgdaEvent>,
    ) -> Result<Self> {
        let abs_path = std::fs::canonicalize(file_path.as_ref())
            .context("Failed to resolve absolute path to .agda file")?;

        let mut child = Command::new("agda")
            .arg("--interaction-json")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .context("Failed to spawn `agda --interaction-json`. Is `agda` in PATH?")?;

        let stdin = child.stdin.take().context("Missing Agda stdin")?;
        let stdout = child.stdout.take().context("Missing Agda stdout")?;

        tokio::spawn(async move {
            let mut lines = BufReader::new(stdout).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                let clean = line.strip_prefix("JSON> ").unwrap_or(&line).trim();
                if clean.is_empty() {
                    continue;
                }
                if let Ok(val) = serde_json::from_str::<Value>(clean)
                    && let Some(ev) = parse_agda_json(&val) {
                        let _ = tx.send(ev);
                    }
            }
            let _ = tx.send(AgdaEvent::ProcessExited(
                "Agda process exited. Press Ctrl+L to reload.".into(),
            ));
        });

        Ok(Self {
            stdin,
            file_path: abs_path,
        })
    }

    pub fn set_file(&mut self, file_path: impl AsRef<Path>) -> Result<()> {
        let abs_path = std::fs::canonicalize(file_path.as_ref())
            .context("Failed to resolve absolute path to .agda file")?;
        self.file_path = abs_path;
        Ok(())
    }

    pub async fn send_iotcm(&mut self, cmd: &str) -> Result<()> {
        let path_str = self.file_path.to_string_lossy().replace('\\', "\\\\");
        let payload = format!(
            "IOTCM \"{}\" NonInteractive Indirect ({})\n",
            path_str, cmd
        );
        self.stdin.write_all(payload.as_bytes()).await?;
        self.stdin.flush().await?;
        Ok(())
    }

    pub async fn load(&mut self) -> Result<()> {
        let path_str = self.file_path.to_string_lossy().replace('\\', "\\\\");
        self.send_iotcm(&format!("Cmd_load \"{}\" []", path_str))
            .await
    }

    pub async fn abort(&mut self) -> Result<()> {
        self.send_iotcm("Cmd_abort").await
    }

    pub async fn goal_type_and_context(&mut self, goal_id: usize) -> Result<()> {
        self.send_iotcm(&format!(
            "Cmd_goal_type_context Simplified {} noRange \"\"",
            goal_id
        ))
        .await
    }

    pub async fn refine(&mut self, goal_id: usize, content: &str) -> Result<()> {
        let escaped = content.replace('"', "\\\"");
        self.send_iotcm(&format!(
            "Cmd_refine_or_intro False {} noRange \"{}\"",
            goal_id, escaped
        ))
        .await
    }

    pub async fn auto_one(&mut self, goal_id: usize, hints: &str) -> Result<()> {
        let escaped = hints.replace('"', "\\\"");
        self.send_iotcm(&format!(
            "Cmd_autoOne Simplified {} noRange \"{}\"",
            goal_id, escaped
        ))
        .await
    }

    pub async fn helper_function(&mut self, goal_id: usize, expr: &str) -> Result<()> {
        let escaped = expr.replace('"', "\\\"");
        self.send_iotcm(&format!(
            "Cmd_helper_function Simplified {} noRange \"{}\"",
            goal_id, escaped
        ))
        .await
    }

    pub async fn case_split(&mut self, goal_id: usize, var_name: &str) -> Result<()> {
        let escaped = var_name.replace('"', "\\\"");
        self.send_iotcm(&format!(
            "Cmd_make_case {} noRange \"{}\"",
            goal_id, escaped
        ))
        .await
    }

    pub async fn normalize(&mut self, expr: &str, active_goal: Option<usize>) -> Result<()> {
        let escaped = expr.replace('"', "\\\"");
        let cmd = match active_goal {
            Some(id) => format!("Cmd_compute DefaultCompute {} noRange \"{}\"", id, escaped),
            None => format!("Cmd_compute_toplevel DefaultCompute \"{}\"", escaped),
        };
        self.send_iotcm(&cmd).await
    }

    pub async fn infer_type(&mut self, expr: &str, active_goal: Option<usize>) -> Result<()> {
        let escaped = expr.replace('"', "\\\"");
        let cmd = match active_goal {
            Some(id) => format!("Cmd_infer Simplified {} noRange \"{}\"", id, escaped),
            None => format!("Cmd_infer_toplevel Simplified \"{}\"", escaped),
        };
        self.send_iotcm(&cmd).await
    }

    pub async fn why_in_scope(&mut self, name: &str, active_goal: Option<usize>) -> Result<()> {
        let escaped = name.replace('"', "\\\"");
        let cmd = match active_goal {
            Some(id) => format!("Cmd_why_in_scope {} noRange \"{}\"", id, escaped),
            None => format!("Cmd_why_in_scope_toplevel \"{}\"", escaped),
        };
        self.send_iotcm(&cmd).await
    }

    pub async fn search_about(&mut self, query: &str) -> Result<()> {
        let escaped = query.replace('"', "\\\"");
        self.send_iotcm(&format!(
            "Cmd_search_about_toplevel Simplified \"{}\"",
            escaped
        ))
        .await
    }
}

fn parse_highlighting_payload(info: &Value) -> Option<AgdaEvent> {
    let remove = info
        .get("remove")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let payload = info.get("payload")?.as_array()?;
    let mut spans = Vec::with_capacity(payload.len());

    for item in payload {
        let range = item.get("range")?.as_array()?;
        if range.len() < 2 {
            continue;
        }
        let start_1 = range[0].as_u64()? as usize;
        let end_1 = range[1].as_u64()? as usize;
        let aspects: Vec<String> = item
            .get("atoms")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|a| a.as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_default();

        let definition_site = item.get("definitionSite").and_then(|ds| {
            let fp = ds.get("filepath")?.as_str()?;
            let pos_1 = ds.get("position")?.as_u64()? as usize;
            Some(DefinitionSite {
                filepath: PathBuf::from(fp),
                char_offset: pos_1.saturating_sub(1),
            })
        });

        let style = style_for_aspects(&aspects).unwrap_or_default();
        if style != Style::default() || definition_site.is_some() {
            spans.push(HighlightSpan {
                range: SpanRange::new(start_1.saturating_sub(1), end_1.saturating_sub(1)),
                style,
                definition_site,
            });
        }
    }

    Some(AgdaEvent::Highlighting { remove, spans })
}

fn parse_agda_json(val: &Value) -> Option<AgdaEvent> {
    let kind = val.get("kind")?.as_str()?;
    match kind {
        "InteractionPoints" => {
            let points = val.get("interactionPoints")?.as_array()?;
            let mut spans = Vec::with_capacity(points.len());
            for pt in points {
                let id = pt.get("id")?.as_u64()? as usize;
                let range = pt.get("range")?.as_array()?.first()?;
                let start_1 = range.get("start")?.get("pos")?.as_u64()? as usize;
                let end_1 = range.get("end")?.get("pos")?.as_u64()? as usize;
                spans.push(GoalSpan::new(
                    id,
                    start_1.saturating_sub(1),
                    end_1.saturating_sub(1),
                ));
            }
            Some(AgdaEvent::InteractionPoints(spans))
        }
        "HighlightingInfo" => {
            let info = val.get("info").unwrap_or(val);
            parse_highlighting_payload(info)
        }
        "GiveAction" => {
            let goal_id = val.get("interactionPoint")?.get("id")?.as_u64()? as usize;
            let give_result = val.get("giveResult")?;
            let result = if let Some(s) = give_result.get("str").and_then(|v| v.as_str()) {
                GiveResult::Text(s.to_string())
            } else if give_result.get("paren").and_then(|v| v.as_bool()) == Some(true) {
                GiveResult::Paren
            } else {
                GiveResult::Keep
            };
            Some(AgdaEvent::GiveAction { goal_id, result })
        }
        "MakeCase" => {
            let clauses = val
                .get("clauses")?
                .as_array()?
                .iter()
                .filter_map(|c| c.as_str().map(String::from))
                .collect();
            Some(AgdaEvent::MakeCase { clauses })
        }
        "DisplayInfo" => {
            let info = val.get("info")?;
            let info_kind = info.get("kind")?.as_str()?;
            match info_kind {
                "HighlightingInfo" => parse_highlighting_payload(info),
                "GoalSpecific" => {
                    let goal_info = info.get("goalInfo")?;
                    let goal_type = goal_info
                        .get("type")
                        .and_then(|v| v.as_str())
                        .unwrap_or("?")
                        .to_string();

                    let context = goal_info
                        .get("entries")
                        .and_then(|v| v.as_array())
                        .map(|arr| {
                            arr.iter()
                                .filter_map(|e| {
                                    let name = e.get("originalName")?.as_str()?;
                                    let ty = e.get("binding")?.as_str()?;
                                    Some(format!("{} : {}", name, ty))
                                })
                                .collect()
                        })
                        .unwrap_or_default();

                    let goal_obj = info.get("goalInfo").unwrap_or(info);
                    let boundaries = goal_obj
                        .get("boundary")
                        .or_else(|| info.get("boundary"))
                        .and_then(|v| v.as_array())
                        .map(|arr| {
                            arr.iter()
                                .filter_map(|b| {
                                    if let Some(s) = b.as_str() {
                                        Some(s.to_string())
                                    } else if let (Some(lhs), Some(rhs)) = (
                                        b.get("lhs").and_then(|v| v.as_str()),
                                        b.get("rhs").and_then(|v| v.as_str()),
                                    ) {
                                        Some(format!("{} → {}", lhs, rhs))
                                    } else {
                                        b.get("constraint")
                                            .or_else(|| b.get("expr"))
                                            .or_else(|| b.get("name"))
                                            .and_then(|s| s.as_str())
                                            .map(String::from)
                                    }
                                })
                                .collect()
                        })
                        .unwrap_or_default();

                    Some(AgdaEvent::GoalInfo {
                        goal_type,
                        context,
                        boundaries,
                    })
                }
                "AllGoalsWarnings" => {
                    let goals = info
                        .get("visibleGoals")
                        .and_then(|v| v.as_array())
                        .map(|arr| {
                            arr.iter()
                                .filter_map(|g| {
                                    let id = g.get("constraintObj")?.get("id")?.as_u64()?;
                                    let ty = g.get("type")?.as_str()?;
                                    Some(format!("?{} : {}", id, ty))
                                })
                                .collect::<Vec<_>>()
                                .join("\n")
                        })
                        .unwrap_or_else(|| "No open goals.".into());
                    Some(AgdaEvent::AllGoals(goals))
                }
                "NormalForm" => {
                    let expr = info.get("expr")?.as_str()?.to_string();
                    Some(AgdaEvent::NormalForm(expr))
                }
                "InferredType" => {
                    let expr = info.get("expr")?.as_str()?.to_string();
                    Some(AgdaEvent::InferredType(expr))
                }
                "HelperFunction" => {
                    let sig = info.get("signature")?.as_str()?.to_string();
                    Some(AgdaEvent::HelperFunction(sig))
                }
                "WhyInScope" => {
                    let msg = info
                        .get("message")
                        .and_then(|v| v.as_str())
                        .unwrap_or("No scope info.")
                        .to_string();
                    Some(AgdaEvent::WhyInScope(msg))
                }
                "SearchAbout" => {
                    let body = info
                        .get("message")
                        .or_else(|| info.get("content"))
                        .and_then(|v| v.as_str())
                        .map(String::from)
                        .unwrap_or_else(|| {
                            let name = info.get("name").and_then(|v| v.as_str()).unwrap_or("");
                            let results = info
                                .get("results")
                                .and_then(|v| v.as_array())
                                .map(|arr| {
                                    arr.iter()
                                        .filter_map(|item| {
                                            let n = item.get("name")?.as_str()?;
                                            let t = item
                                                .get("term")
                                                .or_else(|| item.get("type"))
                                                .and_then(|v| v.as_str())
                                                .unwrap_or("");
                                            Some(format!("  {} : {}", n, t))
                                        })
                                        .collect::<Vec<_>>()
                                        .join("\n")
                                })
                                .unwrap_or_default();
                            if results.is_empty() {
                                format!("No definitions found about '{}'.", name)
                            } else {
                                format!("Definitions about {}:\n{}", name, results)
                            }
                        });
                    Some(AgdaEvent::SearchAboutResult(body))
                }
                "Error" => {
                    let msg = info
                        .get("error")
                        .and_then(|e| e.get("message"))
                        .and_then(|m| m.as_str())
                        .unwrap_or("Unknown Agda error")
                        .to_string();
                    Some(AgdaEvent::Error(msg))
                }
                _ => None,
            }
        }
        "Status" => {
            let checked = val
                .get("status")
                .and_then(|s| s.get("checked"))
                .and_then(|c| c.as_bool())
                .unwrap_or(false);
            Some(AgdaEvent::Status(if checked {
                "Checked ✓".into()
            } else {
                "Unchecked".into()
            }))
        }
        _ => None,
    }
}
