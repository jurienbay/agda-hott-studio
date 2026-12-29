use eframe::egui::Color32;
use ratatui::style::Color as TuiColor;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb(pub u8, pub u8, pub u8);

impl Rgb {
    pub const fn egui(self) -> Color32 {
        Color32::from_rgb(self.0, self.1, self.2)
    }

    pub fn egui_alpha(self, alpha: u8) -> Color32 {
        Color32::from_rgba_unmultiplied(self.0, self.1, self.2, alpha)
    }

    pub const fn ratatui(self) -> TuiColor {
        TuiColor::Rgb(self.0, self.1, self.2)
    }

    pub fn from_hex(hex: &str) -> Option<Self> {
        let clean = hex.trim().trim_start_matches('#');
        if clean.len() != 6 {
            return None;
        }
        let r = u8::from_str_radix(&clean[0..2], 16).ok()?;
        let g = u8::from_str_radix(&clean[2..4], 16).ok()?;
        let b = u8::from_str_radix(&clean[4..6], 16).ok()?;
        Some(Self(r, g, b))
    }
}

/// Optional per-token hex color overrides in `agda-hott-studio.toml` under `[theme_colors]`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ThemeOverrides {
    pub bg_base: Option<String>,
    pub bg_surface: Option<String>,
    pub border: Option<String>,
    pub text_primary: Option<String>,
    pub text_muted: Option<String>,
    pub keyword: Option<String>,
    pub type_ctor: Option<String>,
    pub function: Option<String>,
    pub constructor: Option<String>,
    pub operator: Option<String>,
    pub comment: Option<String>,
    pub hole_bg: Option<String>,
    pub hole_fg: Option<String>,
    pub accent_primary: Option<String>,
    pub accent_secondary: Option<String>,
    pub success: Option<String>,
    pub warning: Option<String>,
    pub error: Option<String>,
    pub ink_local: Option<String>,
    pub ink_active: Option<String>,
}

#[derive(Debug, Clone, Copy)]
pub struct ThemePalette {
    pub name: &'static str,
    pub is_dark: bool,
    // Surfaces & Chrome
    pub bg_base: Rgb,
    pub bg_surface: Rgb,
    pub border: Rgb,
    pub text_primary: Rgb,
    pub text_muted: Rgb,
    // Agda Syntax Tokens
    pub keyword: Rgb,
    pub type_ctor: Rgb,
    pub function: Rgb,
    pub constructor: Rgb,
    pub operator: Rgb,
    pub comment: Rgb,
    pub hole_bg: Rgb,
    pub hole_fg: Rgb,
    // Cubical, Scratchpad & Diagnostics
    pub accent_primary: Rgb,
    pub accent_secondary: Rgb,
    pub success: Rgb,
    pub warning: Rgb,
    pub error: Rgb,
    pub ink_local: Rgb,
    pub ink_active: Rgb,
}

impl ThemePalette {
    pub fn from_config(name: &str, overrides: &ThemeOverrides) -> Self {
        let mut palette = match name.trim().to_ascii_lowercase().as_str() {
            "catppuccin-latte" | "latte" | "light" => Self::catppuccin_latte(),
            "tokyo-night" | "tokyonight" => Self::tokyo_night(),
            "gruvbox-dark" | "gruvbox" => Self::gruvbox_dark(),
            _ => Self::catppuccin_mocha(),
        };
        palette.apply_overrides(overrides);
        palette
    }

    pub const fn preset_names() -> &'static [&'static str] {
        &[
            "catppuccin-mocha",
            "tokyo-night",
            "gruvbox-dark",
            "catppuccin-latte",
        ]
    }

    pub const fn catppuccin_mocha() -> Self {
        Self {
            name: "catppuccin-mocha",
            is_dark: true,
            bg_base: Rgb(18, 22, 30),
            bg_surface: Rgb(30, 30, 46),
            border: Rgb(49, 50, 68),
            text_primary: Rgb(205, 214, 244),
            text_muted: Rgb(147, 153, 178),
            keyword: Rgb(203, 166, 247),
            type_ctor: Rgb(137, 180, 250),
            function: Rgb(137, 220, 235),
            constructor: Rgb(166, 227, 161),
            operator: Rgb(249, 226, 175),
            comment: Rgb(108, 112, 134),
            hole_bg: Rgb(35, 62, 48),
            hole_fg: Rgb(166, 227, 161),
            accent_primary: Rgb(137, 220, 235),
            accent_secondary: Rgb(203, 166, 247),
            success: Rgb(166, 227, 161),
            warning: Rgb(249, 226, 175),
            error: Rgb(243, 139, 168),
            ink_local: Rgb(137, 220, 235),
            ink_active: Rgb(249, 226, 175),
        }
    }

    pub const fn tokyo_night() -> Self {
        Self {
            name: "tokyo-night",
            is_dark: true,
            bg_base: Rgb(22, 22, 30),
            bg_surface: Rgb(26, 27, 38),
            border: Rgb(41, 46, 66),
            text_primary: Rgb(192, 202, 245),
            text_muted: Rgb(120, 124, 153),
            keyword: Rgb(187, 154, 247),
            type_ctor: Rgb(122, 162, 247),
            function: Rgb(125, 207, 255),
            constructor: Rgb(158, 206, 106),
            operator: Rgb(224, 175, 104),
            comment: Rgb(86, 95, 137),
            hole_bg: Rgb(32, 58, 46),
            hole_fg: Rgb(158, 206, 106),
            accent_primary: Rgb(125, 207, 255),
            accent_secondary: Rgb(187, 154, 247),
            success: Rgb(158, 206, 106),
            warning: Rgb(224, 175, 104),
            error: Rgb(247, 118, 142),
            ink_local: Rgb(125, 207, 255),
            ink_active: Rgb(224, 175, 104),
        }
    }

    pub const fn gruvbox_dark() -> Self {
        Self {
            name: "gruvbox-dark",
            is_dark: true,
            bg_base: Rgb(29, 32, 33),
            bg_surface: Rgb(40, 40, 40),
            border: Rgb(60, 56, 54),
            text_primary: Rgb(235, 219, 178),
            text_muted: Rgb(168, 153, 132),
            keyword: Rgb(251, 73, 52),
            type_ctor: Rgb(131, 165, 152),
            function: Rgb(142, 192, 124),
            constructor: Rgb(184, 187, 38),
            operator: Rgb(250, 189, 47),
            comment: Rgb(146, 131, 116),
            hole_bg: Rgb(50, 64, 38),
            hole_fg: Rgb(184, 187, 38),
            accent_primary: Rgb(142, 192, 124),
            accent_secondary: Rgb(211, 134, 155),
            success: Rgb(184, 187, 38),
            warning: Rgb(250, 189, 47),
            error: Rgb(251, 73, 52),
            ink_local: Rgb(131, 165, 152),
            ink_active: Rgb(250, 189, 47),
        }
    }

    pub const fn catppuccin_latte() -> Self {
        Self {
            name: "catppuccin-latte",
            is_dark: false,
            bg_base: Rgb(239, 241, 245),
            bg_surface: Rgb(230, 233, 239),
            border: Rgb(188, 192, 204),
            text_primary: Rgb(76, 79, 105),
            text_muted: Rgb(108, 111, 133),
            keyword: Rgb(136, 57, 239),
            type_ctor: Rgb(30, 102, 245),
            function: Rgb(4, 165, 229),
            constructor: Rgb(64, 160, 43),
            operator: Rgb(223, 142, 29),
            comment: Rgb(140, 143, 161),
            hole_bg: Rgb(204, 232, 212),
            hole_fg: Rgb(64, 160, 43),
            accent_primary: Rgb(4, 165, 229),
            accent_secondary: Rgb(136, 57, 239),
            success: Rgb(64, 160, 43),
            warning: Rgb(223, 142, 29),
            error: Rgb(210, 15, 57),
            ink_local: Rgb(30, 102, 245),
            ink_active: Rgb(223, 142, 29),
        }
    }

    fn apply_overrides(&mut self, ov: &ThemeOverrides) {
        let apply = |dst: &mut Rgb, hex: &Option<String>| {
            if let Some(parsed) = hex.as_deref().and_then(Rgb::from_hex) {
                *dst = parsed;
            }
        };
        apply(&mut self.bg_base, &ov.bg_base);
        apply(&mut self.bg_surface, &ov.bg_surface);
        apply(&mut self.border, &ov.border);
        apply(&mut self.text_primary, &ov.text_primary);
        apply(&mut self.text_muted, &ov.text_muted);
        apply(&mut self.keyword, &ov.keyword);
        apply(&mut self.type_ctor, &ov.type_ctor);
        apply(&mut self.function, &ov.function);
        apply(&mut self.constructor, &ov.constructor);
        apply(&mut self.operator, &ov.operator);
        apply(&mut self.comment, &ov.comment);
        apply(&mut self.hole_bg, &ov.hole_bg);
        apply(&mut self.hole_fg, &ov.hole_fg);
        apply(&mut self.accent_primary, &ov.accent_primary);
        apply(&mut self.accent_secondary, &ov.accent_secondary);
        apply(&mut self.success, &ov.success);
        apply(&mut self.warning, &ov.warning);
        apply(&mut self.error, &ov.error);
        apply(&mut self.ink_local, &ov.ink_local);
        apply(&mut self.ink_active, &ov.ink_active);
    }
}
