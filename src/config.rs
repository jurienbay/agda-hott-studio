use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use eframe::egui;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditorAction {
    Quit,
    Help,
    About,
    Save,
    Load,
    Abort,
    GotoDefinition,
    WhyInScope,
    InsertHole,
    DeleteLine,
    ToggleComment,
    ToggleSketchpad,
    OpenSwitcher,
    CloseBuffer,
    PrevBuffer,
    NextBuffer,
    OpenOutline,
    Undo,
    Redo,
    PromptNormalize,
    PromptInferType,
    HelperFunction,
    InsertHelper,
    AutoProof,
    Refine,
    CaseSplit,
    Copy,
    Cut,
    Paste,
    ScrollGoalUp,
    ScrollGoalDown,
    NextGoal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct KeyBindings {
    pub quit: String,
    pub help: String,
    pub about: String,
    pub save: String,
    pub load: String,
    pub abort: String,
    pub goto_definition: String,
    pub why_in_scope: String,
    pub insert_hole: String,
    pub delete_line: String,
    pub toggle_comment: String,
    pub toggle_sketchpad: String,
    pub open_switcher: String,
    pub close_buffer: String,
    pub prev_buffer: String,
    pub next_buffer: String,
    pub open_outline: String,
    pub undo: String,
    pub redo: String,
    pub prompt_normalize: String,
    pub prompt_infer_type: String,
    pub helper_function: String,
    pub insert_helper: String,
    pub auto_proof: String,
    pub refine: String,
    pub case_split: String,
    pub copy: String,
    pub cut: String,
    pub paste: String,
    pub scroll_goal_up: String,
    pub scroll_goal_down: String,
    pub next_goal: String,
    pub font_size: f32,
}

impl Default for KeyBindings {
    fn default() -> Self {
        Self {
            quit: "Esc".into(),
            help: "F1".into(),
            about: "Shift+F1".into(),
            save: "Ctrl+s".into(),
            load: "Ctrl+l".into(),
            abort: "Ctrl+g".into(),
            goto_definition: "F12".into(),
            why_in_scope: "Alt+?".into(),
            insert_hole: "Ctrl+b".into(),
            delete_line: "Ctrl+k".into(),
            toggle_comment: "Ctrl+/".into(),
            toggle_sketchpad: "Alt+d".into(),
            open_switcher: "Ctrl+p".into(),
            close_buffer: "Ctrl+w".into(),
            prev_buffer: "Alt+Left".into(),
            next_buffer: "Alt+Right".into(),
            open_outline: "Ctrl+o".into(),
            undo: "Ctrl+z".into(),
            redo: "Ctrl+y".into(),
            prompt_normalize: "Ctrl+n".into(),
            prompt_infer_type: "Ctrl+d".into(),
            helper_function: "Ctrl+e".into(),
            insert_helper: "Alt+v".into(),
            auto_proof: "Ctrl+a".into(),
            refine: "Ctrl+r".into(),
            case_split: "Ctrl+c".into(),
            copy: "Ctrl+u".into(),
            cut: "Ctrl+x".into(),
            paste: "Ctrl+v".into(),
            scroll_goal_up: "Alt+Up".into(),
            scroll_goal_down: "Alt+Down".into(),
            next_goal: "Tab".into(),
            font_size: 15.0,
        }
    }
}

impl KeyBindings {
    /// Loads keybindings from `./agda-hott-studio.toml` (or creates it on first launch).
    pub fn load() -> Self {
        let local_path = PathBuf::from("agda-hott-studio.toml");
        if local_path.exists() {
            if let Ok(raw) = fs::read_to_string(&local_path) {
                if let Ok(parsed) = toml::from_str::<KeyBindings>(&raw) {
                    return parsed;
                }
            }
        }

        if let Ok(home) = std::env::var("HOME") {
            let home_cfg = Path::new(&home).join(".config/agda-hott-studio/config.toml");
            if home_cfg.exists() {
                if let Ok(raw) = fs::read_to_string(&home_cfg) {
                    if let Ok(parsed) = toml::from_str::<KeyBindings>(&raw) {
                        return parsed;
                    }
                }
            }
        }

        let defaults = Self::default();
        if let Ok(serialized) = toml::to_string_pretty(&defaults) {
            let header = "# Agda HoTT TUI Keybindings Configuration\n# Format examples: \"Ctrl+l\", \"Alt+Left\", \"F1\", \"Shift+F1\", \"F12\", \"Tab\", \"Esc\"\n\n";
            let _ = fs::write(&local_path, format!("{}{}", header, serialized));
        }
        defaults
    }

    fn entries(&self) -> [(&str, EditorAction); 32] {
        [
            (&self.quit, EditorAction::Quit),
            (&self.help, EditorAction::Help),
            (&self.about, EditorAction::About),
            (&self.save, EditorAction::Save),
            (&self.load, EditorAction::Load),
            (&self.abort, EditorAction::Abort),
            (&self.goto_definition, EditorAction::GotoDefinition),
            (&self.why_in_scope, EditorAction::WhyInScope),
            (&self.insert_hole, EditorAction::InsertHole),
            (&self.delete_line, EditorAction::DeleteLine),
            (&self.toggle_comment, EditorAction::ToggleComment),
            (&self.toggle_sketchpad, EditorAction::ToggleSketchpad),
            (&self.open_switcher, EditorAction::OpenSwitcher),
            (&self.close_buffer, EditorAction::CloseBuffer),
            (&self.prev_buffer, EditorAction::PrevBuffer),
            (&self.next_buffer, EditorAction::NextBuffer),
            (&self.open_outline, EditorAction::OpenOutline),
            (&self.undo, EditorAction::Undo),
            (&self.redo, EditorAction::Redo),
            (&self.prompt_normalize, EditorAction::PromptNormalize),
            (&self.prompt_infer_type, EditorAction::PromptInferType),
            (&self.helper_function, EditorAction::HelperFunction),
            (&self.insert_helper, EditorAction::InsertHelper),
            (&self.auto_proof, EditorAction::AutoProof),
            (&self.refine, EditorAction::Refine),
            (&self.case_split, EditorAction::CaseSplit),
            (&self.copy, EditorAction::Copy),
            (&self.cut, EditorAction::Cut),
            (&self.paste, EditorAction::Paste),
            (&self.scroll_goal_up, EditorAction::ScrollGoalUp),
            (&self.scroll_goal_down, EditorAction::ScrollGoalDown),
            (&self.next_goal, EditorAction::NextGoal),
        ]
    }

    pub fn resolve(&self, key: &KeyEvent) -> Option<EditorAction> {
        for (spec, action) in self.entries() {
            if matches_key_spec(key, spec) {
                return Some(action);
            }
        }
        None
    }

    /// Resolves and consumes a matching configured shortcut from an `egui::InputState`.
    pub fn consume_egui(&self, input: &mut egui::InputState) -> Option<EditorAction> {
        for (spec, action) in self.entries() {
            if let Some((mods, egui_key)) = parse_egui_spec(spec) {
                if input.consume_key(mods, egui_key) {
                    return Some(action);
                }
            }
        }
        None
    }
}

pub fn matches_key_spec(key: &KeyEvent, spec: &str) -> bool {
    let mut req_mods = KeyModifiers::NONE;
    let mut key_part = "";

    for token in spec.split('+') {
        let t = token.trim();
        match t.to_ascii_lowercase().as_str() {
            "ctrl" | "control" => req_mods |= KeyModifiers::CONTROL,
            "alt" => req_mods |= KeyModifiers::ALT,
            "shift" => req_mods |= KeyModifiers::SHIFT,
            _ => key_part = t,
        }
    }

    if key.modifiers != req_mods {
        return false;
    }

    match key_part.to_ascii_lowercase().as_str() {
        "esc" | "escape" => key.code == KeyCode::Esc,
        "tab" => key.code == KeyCode::Tab,
        "enter" | "return" => key.code == KeyCode::Enter,
        "backspace" => key.code == KeyCode::Backspace,
        "delete" | "del" => key.code == KeyCode::Delete,
        "space" => key.code == KeyCode::Char(' '),
        "left" => key.code == KeyCode::Left,
        "right" => key.code == KeyCode::Right,
        "up" => key.code == KeyCode::Up,
        "down" => key.code == KeyCode::Down,
        "home" => key.code == KeyCode::Home,
        "end" => key.code == KeyCode::End,
        "pageup" => key.code == KeyCode::PageUp,
        "pagedown" => key.code == KeyCode::PageDown,
        s if s.starts_with('f') && s.len() >= 2 => s[1..]
            .parse::<u8>()
            .map(|n| key.code == KeyCode::F(n))
            .unwrap_or(false),
        _ => {
            let mut chars = key_part.chars();
            if let (Some(c), None) = (chars.next(), chars.next()) {
                key.code == KeyCode::Char(c)
                    || key.code == KeyCode::Char(c.to_ascii_lowercase())
            } else {
                false
            }
        }
    }
}

fn parse_egui_spec(spec: &str) -> Option<(egui::Modifiers, egui::Key)> {
    let mut mods = egui::Modifiers::NONE;
    let mut key_part = "";

    for token in spec.split('+') {
        let t = token.trim();
        match t.to_ascii_lowercase().as_str() {
            "ctrl" | "control" => mods.ctrl = true,
            "alt" => mods.alt = true,
            "shift" => mods.shift = true,
            _ => key_part = t,
        }
    }

    let key = match key_part.to_ascii_lowercase().as_str() {
        "esc" | "escape" => egui::Key::Escape,
        "tab" => egui::Key::Tab,
        "enter" | "return" => egui::Key::Enter,
        "backspace" => egui::Key::Backspace,
        "delete" | "del" => egui::Key::Delete,
        "space" => egui::Key::Space,
        "left" => egui::Key::ArrowLeft,
        "right" => egui::Key::ArrowRight,
        "up" => egui::Key::ArrowUp,
        "down" => egui::Key::ArrowDown,
        "home" => egui::Key::Home,
        "end" => egui::Key::End,
        "pageup" => egui::Key::PageUp,
        "pagedown" => egui::Key::PageDown,
        "/" | "slash" => egui::Key::Slash,
        "?" | "questionmark" => egui::Key::Questionmark,
        "f1" => egui::Key::F1,
        "f2" => egui::Key::F2,
        "f3" => egui::Key::F3,
        "f4" => egui::Key::F4,
        "f5" => egui::Key::F5,
        "f6" => egui::Key::F6,
        "f7" => egui::Key::F7,
        "f8" => egui::Key::F8,
        "f9" => egui::Key::F9,
        "f10" => egui::Key::F10,
        "f11" => egui::Key::F11,
        "f12" => egui::Key::F12,
        s if s.len() == 1 => egui::Key::from_name(&s.to_ascii_uppercase())?,
        _ => return None,
    };

    Some((mods, key))
}
