use crate::agda::AgdaEvent;
use crate::buffer::{BufferManager, BufferState};
use crate::config::KeyBindings;
use crate::outline::{build_outline_picker, OutlinePicker};
use crate::switcher::{build_file_switcher, FileSwitcher};
use crate::sketchpad::PenSketchpad;
use crate::unicode::UnicodeInput;
use anyhow::Result;
use arboard::Clipboard;
use std::path::PathBuf;

pub enum AgdaFollowUp {
    InspectGoal(usize),
    SaveAndReload,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PromptKind {
    Normalize,
    InferType,
}

pub struct CommandPrompt {
    pub kind: PromptKind,
    pub input: String,
    pub unicode: UnicodeInput,
}

impl CommandPrompt {
    pub fn new(kind: PromptKind, initial: String) -> Self {
        Self {
            kind,
            input: initial,
            unicode: UnicodeInput::new(),
        }
    }

    pub fn push_char(&mut self, c: char) {
        if let Some(text) = self.unicode.push(c) {
            self.input.push_str(&text);
        }
    }

    pub fn backspace(&mut self) {
        if !self.unicode.backspace() {
            self.input.pop();
        }
    }

    pub fn label(&self) -> &'static str {
        match self.kind {
            PromptKind::Normalize => "Normalize expr",
            PromptKind::InferType => "Infer type of",
        }
    }
}

pub struct App {
    pub buffers: BufferManager,
    pub keys: KeyBindings,
    pub clipboard: Option<Clipboard>,
    pub goal_scroll: u16,
    pub unicode: UnicodeInput,
    pub prompt: Option<CommandPrompt>,
    pub outline: Option<OutlinePicker>,
    pub switcher: Option<FileSwitcher>,
    pub show_help: bool,
    pub show_about: bool,
    pub all_goals_summary: String,
    pub goal_display: String,
    pub scratch_display: String,
    pub status_msg: String,
    pub quit_armed: bool,
    pub last_helper_sig: Option<String>,
    pub sketchpad: crate::sketchpad::PenSketchpad,
}

impl App {
    pub fn new(file_path: PathBuf) -> Result<Self> {
        let initial = BufferState::open(file_path)?;
        let keys = KeyBindings::load();
        let status_msg = format!(
            "{}: Help | {}: About | {}: Load | {}: Hole | {}: Auto | {}: Quit",
            keys.help, keys.about, keys.load, keys.insert_hole, keys.auto_proof, keys.quit
        );
        Ok(Self {
            buffers: BufferManager::new(initial),
            keys,
            clipboard: Clipboard::new().ok(),
            goal_scroll: 0,
            unicode: UnicodeInput::new(),
            prompt: None,
            outline: None,
            switcher: None,
            show_help: false,
            show_about: false,
            all_goals_summary: String::new(),
            goal_display: "Press Load (default Ctrl+L) to typecheck & load goals.".into(),
            scratch_display:
                "Press F1 for keybinding cheat-sheet | Shift+F1 for About & License".into(),
            status_msg,
            quit_armed: false,
            last_helper_sig: None,
            sketchpad: PenSketchpad::new(),
        })
    }

    pub fn has_unsaved_buffers(&self) -> bool {
        self.buffers.buffers.iter().any(|b| b.dirty)
    }

    pub fn open_prompt(&mut self, kind: PromptKind) {
        let buf = self.buffers.active();
        let prefill = buf
            .selected_text()
            .filter(|s| !s.contains('\n'))
            .or_else(|| {
                buf.goals
                    .goal_at(buf.cursor_char)
                    .map(|g| g.inner_text(&buf.rope))
            })
            .unwrap_or_default();
        self.prompt = Some(CommandPrompt::new(kind, prefill));
    }

    pub fn open_outline(&mut self) {
        self.outline = Some(build_outline_picker(&self.buffers.active().rope));
    }

    pub fn open_switcher(&mut self) {
        self.switcher = Some(build_file_switcher(&self.buffers));
    }

    pub fn copy_selection(&mut self) {
        let buf = self.buffers.active();
        let text = buf
            .selected_text()
            .unwrap_or_else(|| buf.rope.line(buf.cursor_line_col().0).to_string());

        if let Some(ref mut cb) = self.clipboard {
            match cb.set_text(text.clone()) {
                Ok(()) => {
                    self.buffers.active_mut().selection_anchor = None;
                    self.status_msg = format!("Copied {} chars ✓", text.chars().count());
                }
                Err(e) => self.status_msg = format!("Clipboard copy error: {}", e),
            }
        }
    }

    pub fn cut_selection(&mut self) {
        let Some(text) = self.buffers.active().selected_text() else {
            self.status_msg = "Select text with Shift+Arrows before cutting.".into();
            return;
        };
        if let Some(ref mut cb) = self.clipboard {
            if let Err(e) = cb.set_text(text.clone()) {
                self.status_msg = format!("Clipboard cut error: {}", e);
                return;
            }
        }
        self.buffers.active_mut().delete_backward();
        self.status_msg = format!("Cut {} chars ✓", text.chars().count());
    }

    pub fn paste_clipboard(&mut self) {
        if let Some(Ok(txt)) = self.clipboard.as_mut().map(|cb| cb.get_text()) {
            let normalized = txt.replace("\r\n", "\n");
            let count = normalized.chars().count();
            self.buffers.active_mut().insert_text(&normalized);
            self.status_msg = format!("Pasted {} chars ✓", count);
        }
    }

    pub fn insert_newline_with_indent(&mut self) {
        if let Some(text) = self.unicode.push('\n') {
            self.buffers.active_mut().insert_text(&text);
            return;
        }
        let buf = self.buffers.active();
        let (line_idx, col) = buf.cursor_line_col();
        let line_text = buf.rope.line(line_idx).to_string();
        let clean = line_text.trim_end_matches(&['\r', '\n'][..]);
        let indent: String = clean
            .chars()
            .take_while(|c| *c == ' ' || *c == '\t')
            .collect();
        let before: String = clean.chars().take(col).collect();
        let trimmed = before.trim_end();
        let extra = if trimmed.ends_with("where")
            || trimmed.ends_with("let")
            || trimmed.ends_with("with")
            || trimmed.ends_with('=')
        {
            "  "
        } else {
            ""
        };
        self.buffers
            .active_mut()
            .insert_text(&format!("\n{}{}", indent, extra));
    }

    pub fn insert_hole(&mut self) {
        let buf = self.buffers.active_mut();
        buf.insert_text("{!  !}");
        buf.cursor_char = buf.cursor_char.saturating_sub(3);
        buf.sync_preferred_col();
    }

    pub fn insert_helper_above_current_decl(&mut self) -> bool {
        let Some(sig) = self.last_helper_sig.clone() else {
            self.status_msg = format!(
                "No helper signature yet (type call in {{! !}} & press {}).",
                self.keys.helper_function
            );
            return false;
        };

        let buf = self.buffers.active_mut();
        let (mut line_idx, _) = buf.cursor_line_col();
        while line_idx > 0 {
            let raw = buf.rope.line(line_idx).to_string();
            let trimmed = raw.trim_end_matches(&['\r', '\n'][..]);
            if !trimmed.is_empty()
                && !trimmed.starts_with(' ')
                && !trimmed.starts_with('\t')
                && !trimmed.starts_with("--")
            {
                break;
            }
            line_idx -= 1;
        }

        let insert_pos = buf.rope.line_to_char(line_idx);
        let fn_name = sig
            .split(':')
            .next()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("helper");

        let block = format!("{}\n{} = {{!  !}}\n\n", sig.trim(), fn_name);
        let block_chars = block.chars().count();
        buf.history.record(&buf.rope, buf.cursor_char);
        buf.selection_anchor = None;
        buf.replace_range(insert_pos, insert_pos, &block);
        buf.cursor_char = (insert_pos + block_chars.saturating_sub(5)).min(buf.rope.len_chars());
        buf.sync_preferred_col();
        self.status_msg = format!("Inserted helper `{}` above current lemma ✓", fn_name);
        true
    }

    pub fn handle_agda_event(&mut self, ev: AgdaEvent) -> Option<AgdaFollowUp> {
        match ev {
            AgdaEvent::InteractionPoints(spans) => {
                let buf = self.buffers.active_mut();
                buf.goals.set_goals(spans);
                if let Some(id) = buf.goals.update_cursor(buf.cursor_char) {
                    return Some(AgdaFollowUp::InspectGoal(id));
                }
                if !self.all_goals_summary.is_empty() {
                    self.goal_display = self.all_goals_summary.clone();
                    self.goal_scroll = 0;
                }
            }
            AgdaEvent::Highlighting { remove, spans } => {
                let buf = self.buffers.active_mut();
                if remove {
                    buf.highlighter.clear();
                }
                buf.highlighter.add_spans(spans);
            }
            AgdaEvent::GiveAction { goal_id, result } => {
                if self.buffers.active_mut().apply_give(goal_id, result) {
                    self.status_msg = format!("Filled goal ?{} ✓", goal_id);
                    return Some(AgdaFollowUp::SaveAndReload);
                }
            }
            AgdaEvent::MakeCase { clauses } => {
                if self.buffers.active_mut().apply_make_case(clauses) {
                    self.status_msg = "Case split applied ✓".into();
                    return Some(AgdaFollowUp::SaveAndReload);
                }
            }
            AgdaEvent::GoalInfo {
                goal_type,
                context,
                boundaries,
            } => {
                let header = match self.buffers.active().goals.active_goal_id {
                    Some(id) => format!("Goal ?{}: {}", id, goal_type),
                    None => format!("Goal: {}", goal_type),
                };
                let mut out = format!("{}\n────────────────────────\n", header);
                if !boundaries.is_empty() {
                    out.push_str("Cubical Boundaries:\n");
                    for b in boundaries {
                        out.push_str(&format!("  ⊢ {}\n", b));
                    }
                    out.push_str("────────────────────────\n");
                }
                for c in context {
                    out.push_str(&format!("{}\n", c));
                }
                self.goal_display = out;
                self.goal_scroll = 0;
            }
            AgdaEvent::AllGoals(goals) => {
                self.all_goals_summary =
                    format!("Open Goals ({} to jump):\n{}", self.keys.next_goal, goals);
                if self.buffers.active().goals.active_goal_id.is_none() {
                    self.goal_display = self.all_goals_summary.clone();
                    self.goal_scroll = 0;
                }
            }
            AgdaEvent::NormalForm(expr) => {
                self.scratch_display = format!("Normalized:\n{}", expr);
            }
            AgdaEvent::InferredType(ty) => {
                self.scratch_display = format!("Inferred Type:\n{}", ty);
            }
            AgdaEvent::HelperFunction(sig) => {
                self.scratch_display = format!(
                    "Helper Signature ({} to insert above):\n{}",
                    self.keys.insert_helper, sig
                );
                self.last_helper_sig = Some(sig);
                self.status_msg = format!(
                    "Generated helper signature ✓ — press {} to insert above lemma.",
                    self.keys.insert_helper
                );
            }
            AgdaEvent::WhyInScope(msg) => {
                self.scratch_display = format!("Why In Scope:\n{}", msg);
            }
            AgdaEvent::Error(err) => {
                self.scratch_display = format!("Error:\n{}", err);
            }
            AgdaEvent::Status(st) => {
                self.status_msg = format!(
                    "{} | {}: Help | {}: About | {}: Load | {}: Hole | {}: Auto | {}: Quit",
                    st,
                    self.keys.help,
                    self.keys.about,
                    self.keys.load,
                    self.keys.insert_hole,
                    self.keys.auto_proof,
                    self.keys.quit
                );
            }
            AgdaEvent::ProcessExited(msg) => {
                self.scratch_display = msg.clone();
                self.status_msg = msg;
            }
        }
        None
    }
}
