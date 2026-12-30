use crate::theme::ThemeOverrides;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use eframe::egui;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

macro_rules! define_keybindings {
    ($( $variant:ident => $field:ident : $default:literal ),* $(,)?) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum EditorAction {
            $( $variant, )*
        }

        #[derive(Debug, Clone, Serialize, Deserialize)]
        #[serde(default)]
        pub struct KeyBindings {
            pub font_size: f32,
            pub relay_url: String,
            pub theme: String,
            pub theme_colors: ThemeOverrides,
            $( pub $field: String, )*
        }

        impl Default for KeyBindings {
            fn default() -> Self {
                Self {
                    font_size: 15.0,
                    relay_url: "ws://127.0.0.1:9420".into(),
                    theme: "catppuccin-mocha".into(),
                    theme_colors: ThemeOverrides::default(),
                    $( $field: $default.into(), )*
                }
            }
        }

        impl KeyBindings {
            fn entries(&self) -> impl Iterator<Item = (&str, EditorAction)> {
                [
                    $( (self.$field.as_str(), EditorAction::$variant), )*
                ]
                .into_iter()
            }
        }
    };
}

define_keybindings! {
    Quit             => quit             : "Esc",
    Help             => help             : "F1",
    About            => about            : "Shift+F1",
    Save             => save             : "Ctrl+s",
    Load             => load             : "Ctrl+l",
    Abort            => abort            : "Ctrl+g",
    GotoDefinition   => goto_definition  : "F12",
    WhyInScope       => why_in_scope     : "Alt+?",
    SearchAbout      => search_about     : "Alt+s",
    NarrateGoal      => narrate_goal     : "Alt+r",
    CycleTheme       => cycle_theme      : "Alt+t",
    InsertHole       => insert_hole      : "Ctrl+b",
    DeleteLine       => delete_line      : "Ctrl+k",
    ToggleComment    => toggle_comment   : "Ctrl+/",
    ToggleSketchpad  => toggle_sketchpad : "Alt+d",
    ToggleCollab     => toggle_collab    : "Alt+c",
    OpenSwitcher     => open_switcher    : "Ctrl+p",
    CloseBuffer      => close_buffer     : "Ctrl+w",
    PrevBuffer       => prev_buffer      : "Alt+Left",
    NextBuffer       => next_buffer      : "Alt+Right",
    OpenOutline      => open_outline     : "Ctrl+o",
    Undo             => undo             : "Ctrl+z",
    Redo             => redo             : "Ctrl+y",
    PromptNormalize  => prompt_normalize : "Ctrl+n",
    PromptInferType  => prompt_infer_type: "Ctrl+d",
    HelperFunction   => helper_function  : "Ctrl+e",
    InsertHelper     => insert_helper    : "Alt+v",
    AutoProof        => auto_proof       : "Ctrl+a",
    Refine           => refine           : "Ctrl+r",
    CaseSplit        => case_split       : "Ctrl+c",
    Copy             => copy             : "Ctrl+u",
    Cut              => cut              : "Ctrl+x",
    Paste            => paste            : "Ctrl+v",
    ScrollGoalUp     => scroll_goal_up   : "Alt+Up",
    ScrollGoalDown   => scroll_goal_down : "Alt+Down",
    NextGoal         => next_goal        : "Tab",
}

impl KeyBindings {
    /// Loads keybindings and settings from `./agda-hott-studio.toml` (or creates it on first launch).
    pub fn load() -> Self {
        let local_path = PathBuf::from("agda-hott-studio.toml");
        let home_cfg = std::env::var("HOME")
            .ok()
            .map(|h| Path::new(&h).join(".config/agda-hott-studio/config.toml"));

        let parsed = [&local_path]
            .into_iter()
            .chain(home_cfg.as_ref())
            .filter_map(|p| fs::read_to_string(p).ok())
            .find_map(|raw| toml::from_str::<KeyBindings>(&raw).ok());

        if let Some(cfg) = parsed {
            return cfg;
        }

        let defaults = Self::default();
        if let Ok(serialized) = toml::to_string_pretty(&defaults) {
            let header = "# Agda HoTT Studio Keybindings, Theme & Settings\n# Presets: \"catppuccin-mocha\", \"tokyo-night\", \"gruvbox-dark\", \"catppuccin-latte\"\n# Optional [theme_colors] overrides accept 6-digit hex strings like keyword = \"#cba6f7\"\n\n";
            let _ = fs::write(&local_path, format!("{}{}", header, serialized));
        }
        defaults
    }

    pub fn resolve(&self, key: &KeyEvent) -> Option<EditorAction> {
        self.entries()
            .find_map(|(spec, action)| matches_key_spec(key, spec).then_some(action))
    }

    /// Resolves and consumes a matching configured shortcut from an `egui::InputState`.
    pub fn consume_egui(&self, input: &mut egui::InputState) -> Option<EditorAction> {
        self.entries().find_map(|(spec, action)| {
            let (mods, egui_key) = parse_egui_spec(spec)?;
            input.consume_key(mods, egui_key).then_some(action)
        })
    }
}

fn split_spec(spec: &str) -> (bool, bool, bool, &str) {
    let (mut ctrl, mut alt, mut shift, mut key_part) = (false, false, false, "");
    for token in spec.split('+').map(str::trim) {
        match token.to_ascii_lowercase().as_str() {
            "ctrl" | "control" => ctrl = true,
            "alt" => alt = true,
            "shift" => shift = true,
            _ => key_part = token,
        }
    }
    (ctrl, alt, shift, key_part)
}

pub fn matches_key_spec(key: &KeyEvent, spec: &str) -> bool {
    let (ctrl, alt, shift, key_part) = split_spec(spec);

    // Handle macOS Option+letter composed characters when Option-as-Meta is disabled
    if alt && !ctrl && !shift && key.modifiers == KeyModifiers::NONE {
        let mac_opt_char = match key_part.to_ascii_lowercase().as_str() {
            "s" => Some('ß'),
            "d" => Some('∂'),
            "v" => Some('√'),
            "r" => Some('®'),
            "t" => Some('†'),
            "?" => Some('¿'),
            _ => None,
        };
        if let Some(composed) = mac_opt_char {
            if key.code == KeyCode::Char(composed) {
                return true;
            }
        }
    }

    let mut req_mods = KeyModifiers::NONE;
    if ctrl {
        req_mods |= KeyModifiers::CONTROL;
    }
    if alt {
        req_mods |= KeyModifiers::ALT;
    }
    if shift {
        req_mods |= KeyModifiers::SHIFT;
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
        s if s.starts_with('f') && s.len() >= 2 => {
            s[1..].parse::<u8>().is_ok_and(|n| key.code == KeyCode::F(n))
        }
        _ => {
            let mut chars = key_part.chars();
            match (chars.next(), chars.next()) {
                (Some(c), None) => {
                    key.code == KeyCode::Char(c)
                        || key.code == KeyCode::Char(c.to_ascii_lowercase())
                }
                _ => false,
            }
        }
    }
}

fn parse_egui_spec(spec: &str) -> Option<(egui::Modifiers, egui::Key)> {
    let (ctrl, alt, shift, key_part) = split_spec(spec);
    let mods = egui::Modifiers {
        ctrl,
        alt,
        shift,
        ..Default::default()
    };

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
        other => egui::Key::from_name(&other.to_ascii_uppercase())?,
    };

    Some((mods, key))
}
