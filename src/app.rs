use crate::agda::AgdaEvent;
use crate::buffer::{BufferManager, BufferState};
use crate::collab::{CollabMsg, CollabSession, RemotePeer};
use crate::config::{EditorAction, KeyBindings};
use crate::narrator::{verbalize_error, verbalize_goal, MathNarrator};
use crate::outline::{build_outline_picker, OutlinePicker};
use crate::search::SearchAboutState;
use crate::sketchpad::PenSketchpad;
use crate::switcher::{build_file_switcher, FileSwitcher};
use crate::theme::ThemePalette;
use crate::unicode::UnicodeInput;
use anyhow::Result;
use arboard::Clipboard;
use std::ops::Range;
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

pub enum AppEffect {
    Quit,
    Load,
    Abort,
    SwitchFile(PathBuf),
    WhyInScope { name: String, goal_id: Option<usize> },
    HelperFunction { goal_id: usize, expr: String },
    AutoProof { goal_id: usize, hints: String },
    Refine { goal_id: usize, expr: String },
    CaseSplit { goal_id: usize, var: String },
}

#[derive(Debug, Clone)]
pub struct AgdaErrorSpan {
    pub line: usize,      // 1-based line number
    pub col_start: usize, // 1-based start column
    pub line_end: usize,  // 1-based end line number
    pub col_end: usize,   // 1-based end column (exclusive)
    pub summary: String,
}

/// Parses Agda error locations in either `File.agda:12,5-19`, `File.lagda.md:12,5-19`,
/// or bare `12,5-19` / `12,5-14,8` formats from `--interaction-json`.
pub fn parse_agda_error_spans(raw_err: &str) -> Vec<AgdaErrorSpan> {
    let mut out: Vec<AgdaErrorSpan> = Vec::new();
    let lines: Vec<&str> = raw_err.lines().collect();

    for (idx, line) in lines.iter().enumerate() {
        let trimmed = line.trim();
        let after_file = if let Some((_, rest)) = trimmed.split_once(".agda:") {
            rest
        } else if let Some((_, rest)) = trimmed.split_once(".lagda:") {
            rest
        } else if let Some((_, rest)) = trimmed.split_once(".lagda.md:") {
            rest
        } else {
            continue;
        };

        // Strip trailing `: error: [NotInScope]` or `:`
        let loc_part = after_file.split(':').next().unwrap_or("").trim();

        // Agda 2.7+ uses `19.16-21`, older Agda uses `19,16-21`
        let sep = if loc_part.contains('.') { '.' } else { ',' };
        let Some((l1_str, rest)) = loc_part.split_once(sep) else {
            continue;
        };
        let Ok(line_start) = l1_str.trim().parse::<usize>() else {
            continue;
        };

        let (col_start, line_end, col_end) = if let Some((c1_str, right_str)) = rest.split_once('-') {
            let Ok(c1) = c1_str.trim().parse::<usize>() else {
                continue;
            };
            if let Some((l2_str, c2_str)) = right_str.split_once(sep) {
                let l2 = l2_str.trim().parse::<usize>().unwrap_or(line_start);
                let c2 = c2_str.trim().parse::<usize>().unwrap_or(c1 + 1);
                (c1, l2, c2)
            } else {
                let c2 = right_str.trim().parse::<usize>().unwrap_or(c1 + 1);
                (c1, line_start, c2)
            }
        } else {
            let c1 = rest.trim().parse::<usize>().unwrap_or(1);
            (c1, line_start, c1 + 1)
        };

        if out.iter().any(|e| e.line == line_start && e.col_start == col_start) {
            continue;
        }

        let summary = lines
            .get(idx + 1)
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| format!("Error at Ln {}, Col {}", line_start, col_start));

        out.push(AgdaErrorSpan {
            line: line_start,
            col_start,
            line_end,
            col_end,
            summary,
        });
    }
    out
}

pub fn compute_agda_newline_indent(line_before_cursor: &str, full_line: &str) -> String {
    let base_indent: String = full_line
        .chars()
        .take_while(|c| *c == ' ' || *c == '\t')
        .collect();

    let code_before = match line_before_cursor.find("--") {
        Some(idx) => &line_before_cursor[..idx],
        None => line_before_cursor,
    };
    let trimmed = code_before.trim_end();

    if trimmed.is_empty() {
        return format!("\n{}", base_indent);
    }

    let open_braces = trimmed.chars().filter(|&c| c == '{' || c == '(').count();
    let close_braces = trimmed.chars().filter(|&c| c == '}' || c == ')').count();
    let has_unclosed_group = open_braces > close_braces;

    let opens_block = trimmed.ends_with("where")
        || trimmed.ends_with("let")
        || trimmed.ends_with("with")
        || trimmed.ends_with("do")
        || trimmed.ends_with('=')
        || trimmed.ends_with('→')
        || trimmed.ends_with("->")
        || trimmed.ends_with('{')
        || has_unclosed_group;

    let is_standalone_where = trimmed.trim_start() == "where";

    if opens_block || is_standalone_where {
        format!("\n{}  ", base_indent)
    } else if trimmed.starts_with('}') || trimmed.starts_with(')') {
        let dedented = base_indent.strip_prefix("  ").unwrap_or(&base_indent);
        format!("\n{}", dedented)
    } else {
        format!("\n{}", base_indent)
    }
}

pub struct App {
    pub buffers: BufferManager,
    pub keys: KeyBindings,
    pub theme: ThemePalette,
    pub clipboard: Option<Clipboard>,
    pub internal_clipboard: String,
    pub goal_scroll: u16,
    pub unicode: UnicodeInput,
    pub prompt: Option<CommandPrompt>,
    pub outline: Option<OutlinePicker>,
    pub switcher: Option<FileSwitcher>,
    pub show_help: bool,
    pub show_about: bool,
    pub show_collab: bool,
    pub following_peer: Option<u64>,
    pub search_about: Option<SearchAboutState>,
    pub narrator: MathNarrator,
    pub all_goals_summary: String,
    pub goal_display: String,
    pub goal_display_gui: String,
    pub scratch_display: String,
    pub error_spans: Vec<AgdaErrorSpan>,
    pub status_msg: String,
    pub quit_armed: bool,
    pub last_helper_sig: Option<String>,
    pub sketchpad: PenSketchpad,
    pub active_square: Option<crate::cubical::CubicalSquare>,
    pub collab: Option<CollabSession>,
}

impl App {
    pub fn new(file_path: PathBuf) -> Result<Self> {
        let initial = BufferState::open(file_path)?;
        let keys = KeyBindings::load();
        let theme = ThemePalette::from_config(&keys.theme, &keys.theme_colors);
        let status_msg = format!(
            "{}: Help | {}: About | {}: Load | {}: Hole | {}: Auto | {}: Quit",
            keys.help, keys.about, keys.load, keys.insert_hole, keys.auto_proof, keys.quit
        );
        Ok(Self {
            buffers: BufferManager::new(initial),
            keys,
            theme,
            clipboard: Clipboard::new().ok(),
            internal_clipboard: String::new(),
            goal_scroll: 0,
            unicode: UnicodeInput::new(),
            prompt: None,
            outline: None,
            switcher: None,
            show_help: false,
            show_about: false,
            show_collab: false,
            following_peer: None,
            search_about: None,
            narrator: MathNarrator::new(),
            all_goals_summary: String::new(),
            goal_display: "Press Load (default Ctrl+L) to typecheck & load goals.".into(),
            goal_display_gui: "Press Load (default Ctrl+L) to typecheck & load goals.".into(),
            scratch_display:
                "Press F1 for keybinding cheat-sheet | Shift+F1 for About & License".into(),
            error_spans: Vec::new(),
            status_msg,
            quit_armed: false,
            last_helper_sig: None,
            sketchpad: PenSketchpad::new(),
            active_square: None,
            collab: None,
        })
    }

    pub fn error_char_ranges(&self) -> Vec<Range<usize>> {
        let rope = &self.buffers.active().rope;
        let total_lines = rope.len_lines();
        let total_chars = rope.len_chars();
        let mut ranges = Vec::new();

        for sp in &self.error_spans {
            if sp.line == 0 || sp.line > total_lines {
                continue;
            }
            let l_start = sp.line - 1;
            let l_end = sp
                .line_end
                .saturating_sub(1)
                .min(total_lines.saturating_sub(1));
            let start_char =
                (rope.line_to_char(l_start) + sp.col_start.saturating_sub(1)).min(total_chars);
            let end_char = (rope.line_to_char(l_end) + sp.col_end.saturating_sub(1))
                .max(start_char + 1)
                .min(total_chars);
            if start_char < end_char {
                ranges.push(start_char..end_char);
            }
        }
        ranges
    }

    pub fn cycle_theme(&mut self) {
        let presets = ThemePalette::preset_names();
        let idx = presets
            .iter()
            .position(|&p| p == self.theme.name)
            .map(|i| (i + 1) % presets.len())
            .unwrap_or(0);
        let next_name = presets[idx];
        self.keys.theme = next_name.to_string();
        self.theme = ThemePalette::from_config(next_name, &self.keys.theme_colors);
        self.status_msg = format!("Theme: {}", self.theme.name);
    }

    pub fn narrate_current(&mut self) {
        let text = if !self.narrator.last_spoken.is_empty() {
            self.narrator.last_spoken.clone()
        } else if self.scratch_display.starts_with("Error:") {
            verbalize_error(&self.scratch_display)
        } else {
            self.goal_display_gui.clone()
        };
        if self.narrator.speak(&text) {
            self.status_msg = format!("🔊 {}", text);
        } else {
            self.status_msg = format!("🗣 {}", text);
        }
    }

    pub fn has_unsaved_buffers(&self) -> bool {
        self.buffers.iter_tabs().any(|(b, _)| b.dirty)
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

        let count = text.chars().count();
        self.internal_clipboard = text.clone();
        self.buffers.active_mut().selection_anchor = None;

        if let Some(ref mut cb) = self.clipboard {
            match cb.set_text(text) {
                Ok(()) => self.status_msg = format!("Copied {} chars ✓", count),
                Err(e) => {
                    self.status_msg = format!("Copied {} chars (local buffer; OS clipboard: {})", count, e);
                }
            }
        } else {
            self.status_msg = format!("Copied {} chars (local buffer) ✓", count);
        }
    }

    pub fn cut_selection(&mut self) {
        let Some(text) = self.buffers.active().selected_text() else {
            self.status_msg = "Select text with Shift+Arrows before cutting.".into();
            return;
        };
        let count = text.chars().count();
        self.internal_clipboard = text.clone();
        if let Some(ref mut cb) = self.clipboard {
            let _ = cb.set_text(text);
        }
        self.buffers.active_mut().delete_backward();
        self.status_msg = format!("Cut {} chars ✓", count);
    }

    pub fn paste_clipboard(&mut self) {
        let text = self
            .clipboard
            .as_mut()
            .and_then(|cb| cb.get_text().ok())
            .filter(|s| !s.is_empty())
            .or_else(|| (!self.internal_clipboard.is_empty()).then(|| self.internal_clipboard.clone()));

        let Some(txt) = text else {
            self.status_msg = "Clipboard is empty.".into();
            return;
        };
        let normalized = txt.replace("\r\n", "\n");
        let count = normalized.chars().count();
        self.buffers.active_mut().insert_text(&normalized);
        self.status_msg = format!("Pasted {} chars ✓", count);
    }

    pub fn insert_newline_with_indent(&mut self) {
        if self.unicode.is_active() {
            if let Some(text) = self.unicode.push('\n') {
                self.buffers.active_mut().insert_text(&text);
            }
            return;
        }
        let buf = self.buffers.active();
        let (line_idx, col) = buf.cursor_line_col();
        let line_text = buf.rope.line(line_idx).to_string();
        let clean = line_text.trim_end_matches(&['\r', '\n'][..]);
        let before: String = clean.chars().take(col).collect();
        let insertion = compute_agda_newline_indent(&before, clean);
        self.buffers.active_mut().insert_text(&insertion);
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

    /// Drains inbound CRDT & blackboard messages sequentially on the UI thread.
    /// Returns `(text_changed, follow_cursor_target)`.
    pub fn poll_collab(&mut self) -> (bool, Option<usize>) {
        let Some(ref mut session) = self.collab else {
            return (false, None);
        };

        session.maybe_seed_initial();

        let mut text_changed = false;
        let mut follow_target = None;

        while let Ok(msg) = session.rx.try_recv() {
            match msg {
                CollabMsg::Hello {
                    peer_id,
                    name,
                    color,
                } if peer_id != session.peer_id => {
                    self.status_msg = format!("🌐 {} joined the blackboard", name);
                    session.peers.insert(
                        peer_id,
                        RemotePeer {
                            name,
                            color,
                            cursor_char: 0,
                            active_goal: None,
                            live_stroke: Vec::new(),
                        },
                    );
                    session.send_sync_step1();
                }
                CollabMsg::SyncStep1 {
                    peer_id,
                    state_vector,
                } if peer_id != session.peer_id => {
                    session.reply_sync_step1(&state_vector);
                }
                CollabMsg::SyncUpdate { peer_id, update } if peer_id != session.peer_id => {
                    if let Some(new_text) = session.apply_remote_update(&update) {
                        let buf = self.buffers.active_mut();
                        let old_text = buf.rope.to_string();
                        if old_text != new_text {
                            let prefix_chars = old_text
                                .chars()
                                .zip(new_text.chars())
                                .take_while(|(a, b)| a == b)
                                .count();
                            if prefix_chars <= buf.cursor_char {
                                let delta = new_text.chars().count() as isize
                                    - old_text.chars().count() as isize;
                                buf.cursor_char =
                                    (buf.cursor_char as isize + delta).max(0) as usize;
                            }
                            buf.rope = ropey::Rope::from_str(&new_text);
                            buf.cursor_char = buf.cursor_char.min(buf.rope.len_chars());
                            buf.dirty = true;
                            text_changed = true;
                        }
                    }
                }
                CollabMsg::CursorMove {
                    peer_id,
                    char_offset,
                    active_goal,
                } if peer_id != session.peer_id => {
                    if let Some(peer) = session.peers.get_mut(&peer_id) {
                        peer.cursor_char = char_offset;
                        peer.active_goal = active_goal;
                    }
                    if self.following_peer == Some(peer_id) {
                        follow_target = Some(char_offset);
                    }
                }
                CollabMsg::LiveInk { peer_id, points } if peer_id != session.peer_id => {
                    if let Some(peer) = session.peers.get_mut(&peer_id) {
                        peer.live_stroke = points;
                    }
                }
                CollabMsg::CommitStroke {
                    peer_id,
                    color,
                    points,
                } if peer_id != session.peer_id => {
                    if let Some(peer) = session.peers.get_mut(&peer_id) {
                        peer.live_stroke.clear();
                    }
                    self.sketchpad.add_remote_stroke(color, &points);
                }
                CollabMsg::ClearPad { peer_id } if peer_id != session.peer_id => {
                    self.sketchpad.clear();
                    for peer in session.peers.values_mut() {
                        peer.live_stroke.clear();
                    }
                }
                CollabMsg::Disconnected(reason) => {
                    session.connected = false;
                    self.following_peer = None;
                    self.status_msg = format!("⚠ Collab disconnected: {}", reason);
                }
                _ => {}
            }
        }
        (text_changed, follow_target)
    }

    pub fn handle_agda_event(&mut self, ev: AgdaEvent) -> Option<AgdaFollowUp> {
        match ev {
            AgdaEvent::InteractionPoints(spans) => {
                let buf = self.buffers.active_mut();
                buf.goals.set_goals(spans);
                if let Some(id) = buf.goals.update_cursor(buf.cursor_char) {
                    return Some(AgdaFollowUp::InspectGoal(id));
                }
                self.active_square = None;
                if !self.all_goals_summary.is_empty() {
                    self.goal_display = self.all_goals_summary.clone();
                    self.goal_display_gui = self.all_goals_summary.clone();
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
                let goal_id = self.buffers.active().goals.active_goal_id;
                let header = match goal_id {
                    Some(id) => format!("Goal ?{}: {}", id, goal_type),
                    None => format!("Goal: {}", goal_type),
                };
                self.active_square = crate::cubical::CubicalSquare::from_boundaries(&boundaries);

                let spoken = verbalize_goal(
                    goal_id,
                    &goal_type,
                    self.active_square.as_ref(),
                    &context,
                );
                self.narrator.last_spoken = spoken.clone();
                if self.narrator.auto_narrate {
                    self.narrator.speak(&spoken);
                }

                let mut ctx_lines = String::new();
                for c in context {
                    ctx_lines.push_str(&format!("{}\n", c));
                }

                // TUI text (includes ASCII box diagram)
                let mut tui_out = format!("{}\n────────────────────────\n", header);
                if let Some(ref sq) = self.active_square {
                    tui_out.push_str(&sq.render_ascii(goal_id));
                    tui_out.push_str("────────────────────────\n");
                } else if !boundaries.is_empty() {
                    tui_out.push_str("Cubical Boundaries:\n");
                    for b in &boundaries {
                        tui_out.push_str(&format!("  ⊢ {}\n", b));
                    }
                    tui_out.push_str("────────────────────────\n");
                }
                tui_out.push_str(&ctx_lines);

                // GUI text (vector square renders above this, so keep text clean)
                let mut gui_out = format!("{}\n────────────────────────\n", header);
                if self.active_square.is_none() && !boundaries.is_empty() {
                    gui_out.push_str("Cubical Boundaries:\n");
                    for b in &boundaries {
                        gui_out.push_str(&format!("  ⊢ {}\n", b));
                    }
                    gui_out.push_str("────────────────────────\n");
                }
                gui_out.push_str(&ctx_lines);

                self.goal_display = tui_out;
                self.goal_display_gui = gui_out;
                self.goal_scroll = 0;
            }
            AgdaEvent::AllGoals(goals) => {
                self.all_goals_summary =
                    format!("Open Goals ({} to jump):\n{}", self.keys.next_goal, goals);
                if self.scratch_display.starts_with("Error:")
                    || self.scratch_display == "Typechecking..."
                {
                    self.scratch_display = "No errors ✓".into();
                    self.error_spans.clear();
                }
                if self.buffers.active().goals.active_goal_id.is_none() {
                    self.goal_display = self.all_goals_summary.clone();
                    self.goal_display_gui = self.all_goals_summary.clone();
                    self.goal_scroll = 0;
                    self.active_square = None;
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
            AgdaEvent::SearchAboutResult(text) => {
                if let Some(ref mut modal) = self.search_about {
                    modal.set_results(text);
                } else {
                    self.scratch_display = text;
                }
            }
            AgdaEvent::Error(err) => {
                let spoken = verbalize_error(&err);
                self.narrator.last_spoken = spoken.clone();
                if self.narrator.auto_narrate {
                    self.narrator.speak(&spoken);
                }
                self.error_spans = parse_agda_error_spans(&err);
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

    /// Executes a frontend-agnostic editor action and returns any backend Agda/window effect.
    pub fn perform_action(&mut self, action: EditorAction) -> Result<Option<AppEffect>> {
        if action != EditorAction::Quit {
            self.quit_armed = false;
        }

        match action {
            EditorAction::Quit => {
                if self.show_collab {
                    self.show_collab = false;
                } else if self.show_about {
                    self.show_about = false;
                } else if self.show_help {
                    self.show_help = false;
                } else if self.sketchpad.open {
                    self.sketchpad.open = false;
                } else if self.has_unsaved_buffers() && !self.quit_armed {
                    self.quit_armed = true;
                    self.status_msg = format!(
                        "Unsaved changes! Press {} again to quit, or {} to save.",
                        self.keys.quit, self.keys.save
                    );
                } else {
                    self.narrator.stop();
                    return Ok(Some(AppEffect::Quit));
                }
            }
            EditorAction::Help => self.show_help = !self.show_help,
            EditorAction::About => self.show_about = !self.show_about,
            EditorAction::NarrateGoal => self.narrate_current(),
            EditorAction::CycleTheme => self.cycle_theme(),
            EditorAction::ToggleSketchpad => self.sketchpad.open = !self.sketchpad.open,
            EditorAction::ToggleCollab => {
                if self.collab.is_some() {
                    self.show_collab = !self.show_collab;
                } else {
                    self.status_msg = "Not in a collab session (launch with --room, --host, or --join).".into();
                }
            }
            EditorAction::Save => {
                self.buffers.active_mut().save()?;
                self.status_msg = "Saved file ✓".into();
            }
            EditorAction::Load => {
                self.buffers.active_mut().save()?;
                self.status_msg = "Typechecking...".into();
                self.scratch_display = "Typechecking...".into();
                self.error_spans.clear();
                return Ok(Some(AppEffect::Load));
            }
            EditorAction::Abort => {
                self.status_msg = "Aborting Agda command...".into();
                return Ok(Some(AppEffect::Abort));
            }
            EditorAction::WhyInScope => {
                let goal_id = self.buffers.active().goals.active_goal_id;
                if let Some(name) = self.buffers.active().identifier_at_cursor() {
                    return Ok(Some(AppEffect::WhyInScope { name, goal_id }));
                }
                self.status_msg = "Place cursor on a symbol before querying scope.".into();
            }
            EditorAction::SearchAbout => {
                let seed = self
                    .buffers
                    .active()
                    .identifier_at_cursor()
                    .unwrap_or_default();
                self.search_about = Some(SearchAboutState::new(seed));
            }
            EditorAction::ToggleComment => self.buffers.active_mut().toggle_comment(),
            EditorAction::GotoDefinition => {
                let site = {
                    let buf = self.buffers.active();
                    buf.highlighter.definition_at(buf.cursor_char).cloned()
                };
                if let Some(site) = site {
                    if self.buffers.active().dirty {
                        self.buffers.active_mut().save()?;
                    }
                    match self.buffers.open_or_switch(site.filepath) {
                        Ok(opened) => {
                            let buf = self.buffers.active_mut();
                            buf.selection_anchor = None;
                            buf.cursor_char = site.char_offset.min(buf.rope.len_chars());
                            buf.h_scroll = 0;
                            buf.sync_preferred_col();
                            return Ok(Some(AppEffect::SwitchFile(opened)));
                        }
                        Err(e) => self.scratch_display = format!("Definition open error:\n{}", e),
                    }
                } else {
                    self.status_msg = format!(
                        "No definition under cursor (load with {} first).",
                        self.keys.load
                    );
                }
            }
            EditorAction::InsertHole => self.insert_hole(),
            EditorAction::DeleteLine => self.buffers.active_mut().delete_line(),
            EditorAction::OpenSwitcher => self.open_switcher(),
            EditorAction::CloseBuffer => match self.buffers.close_active()? {
                Some(next) => return Ok(Some(AppEffect::SwitchFile(next))),
                None => self.status_msg = "Cannot close the last open buffer.".into(),
            },
            EditorAction::PrevBuffer | EditorAction::NextBuffer => {
                if self.buffers.len() > 1 {
                    if self.buffers.active().dirty {
                        self.buffers.active_mut().save()?;
                    }
                    let delta = if action == EditorAction::PrevBuffer { -1 } else { 1 };
                    if let Some(target) = self.buffers.cycle(delta) {
                        return Ok(Some(AppEffect::SwitchFile(target)));
                    }
                }
            }
            EditorAction::OpenOutline => self.open_outline(),
            EditorAction::Undo => {
                if self.buffers.active_mut().undo() {
                    self.status_msg = "Undo ✓ (reloading Agda...)".into();
                    self.buffers.active_mut().save()?;
                    return Ok(Some(AppEffect::Load));
                }
                self.status_msg = "Nothing to undo.".into();
            }
            EditorAction::Redo => {
                if self.buffers.active_mut().redo() {
                    self.status_msg = "Redo ✓ (reloading Agda...)".into();
                    self.buffers.active_mut().save()?;
                    return Ok(Some(AppEffect::Load));
                }
                self.status_msg = "Nothing to redo.".into();
            }
            EditorAction::PromptNormalize => self.open_prompt(PromptKind::Normalize),
            EditorAction::PromptInferType => self.open_prompt(PromptKind::InferType),
            EditorAction::HelperFunction
            | EditorAction::AutoProof
            | EditorAction::Refine
            | EditorAction::CaseSplit => {
                let goal = {
                    let buf = self.buffers.active();
                    buf.goals
                        .goal_at(buf.cursor_char)
                        .map(|g| (g.id, g.inner_text(&buf.rope)))
                };
                let Some((goal_id, inner)) = goal else {
                    self.status_msg = "Move cursor inside a {! !} hole first.".into();
                    return Ok(None);
                };
                match action {
                    EditorAction::HelperFunction if inner.is_empty() => {
                        self.status_msg = "Type helper call inside {! helper args !} first.".into();
                    }
                    EditorAction::CaseSplit if inner.is_empty() => {
                        self.status_msg = "Type variable name inside {! var !} first.".into();
                    }
                    EditorAction::HelperFunction => {
                        self.buffers.active_mut().save()?;
                        return Ok(Some(AppEffect::HelperFunction { goal_id, expr: inner }));
                    }
                    EditorAction::AutoProof => {
                        self.buffers.active_mut().save()?;
                        self.status_msg = format!("Searching proof for ?{}...", goal_id);
                        return Ok(Some(AppEffect::AutoProof { goal_id, hints: inner }));
                    }
                    EditorAction::Refine => {
                        self.buffers.active_mut().save()?;
                        return Ok(Some(AppEffect::Refine { goal_id, expr: inner }));
                    }
                    EditorAction::CaseSplit => {
                        self.buffers.active_mut().save()?;
                        return Ok(Some(AppEffect::CaseSplit { goal_id, var: inner }));
                    }
                    _ => unreachable!(),
                }
            }
            EditorAction::InsertHelper => {
                if self.insert_helper_above_current_decl() {
                    self.buffers.active_mut().save()?;
                    return Ok(Some(AppEffect::Load));
                }
            }
            EditorAction::Copy => self.copy_selection(),
            EditorAction::Cut => self.cut_selection(),
            EditorAction::Paste => self.paste_clipboard(),
            EditorAction::ScrollGoalUp => self.goal_scroll = self.goal_scroll.saturating_sub(2),
            EditorAction::ScrollGoalDown => self.goal_scroll = self.goal_scroll.saturating_add(2),
            EditorAction::NextGoal => {
                let buf = self.buffers.active_mut();
                buf.selection_anchor = None;
                if let Some(pos) = buf.goals.next_goal_cursor(buf.cursor_char) {
                    buf.cursor_char = pos;
                    buf.sync_preferred_col();
                }
            }
        }
        Ok(None)
    }
}
