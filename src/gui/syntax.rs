use crate::buffer::BufferState;
use crate::theme::ThemePalette;
use eframe::egui::{text::LayoutJob, Color32, FontId, TextFormat};
use ratatui::style::Color as RColor;

fn map_ratatui_color(c: RColor, theme: &ThemePalette) -> Color32 {
    match c {
        RColor::Black => theme.bg_base.egui(),
        RColor::Red | RColor::LightRed => theme.error.egui(),
        RColor::Green | RColor::LightGreen => theme.constructor.egui(),
        RColor::Yellow | RColor::LightYellow => theme.operator.egui(),
        RColor::Blue | RColor::LightBlue => theme.type_ctor.egui(),
        RColor::Magenta | RColor::LightMagenta => theme.keyword.egui(),
        RColor::Cyan | RColor::LightCyan => theme.function.egui(),
        RColor::Gray => theme.text_primary.egui(),
        RColor::DarkGray => theme.comment.egui(),
        RColor::White => theme.text_primary.egui(),
        RColor::Rgb(r, g, b) => Color32::from_rgb(r, g, b),
        _ => theme.text_primary.egui(),
    }
}

/// Builds an `egui::text::LayoutJob` from the buffer's semantic highlights and `{! !}` goals.
pub fn build_highlighted_job(
    text: &str,
    buf: &BufferState,
    font_size: f32,
    theme: &ThemePalette,
) -> LayoutJob {
    let mut job = LayoutJob::default();
    let char_len = text.chars().count();
    if char_len == 0 {
        return job;
    }

    let default_fg = theme.text_primary.egui();
    let mut cell_styles: Vec<(Color32, Color32)> = vec![(default_fg, Color32::TRANSPARENT); char_len];

    // 1. Apply Agda semantic highlighting spans mapped through active theme
    for hl in &buf.highlighter.spans {
        let s = hl.range.start.min(char_len);
        let e = hl.range.end.min(char_len);
        if s >= e {
            continue;
        }
        let fg = hl
            .style
            .fg
            .map(|c| map_ratatui_color(c, theme))
            .unwrap_or(default_fg);
        let bg = hl
            .style
            .bg
            .map(|c| map_ratatui_color(c, theme))
            .unwrap_or(Color32::TRANSPARENT);
        for pair in &mut cell_styles[s..e] {
            *pair = (fg, bg);
        }
    }

    // 2. Overlay `{! !}` goal spans on top
    for goal in &buf.goals.goals {
        let s = goal.range.start.min(char_len);
        let e = goal.range.end.min(char_len);
        if s >= e {
            continue;
        }
        let is_active = buf.goals.active_goal_id == Some(goal.id);
        let (fg, bg) = if is_active {
            (theme.bg_base.egui(), theme.accent_primary.egui())
        } else {
            (theme.hole_fg.egui(), theme.hole_bg.egui())
        };
        for pair in &mut cell_styles[s..e] {
            *pair = (fg, bg);
        }
    }

    // 3. Merge consecutive characters with identical `(fg, bg)` into `LayoutSection`s
    let font_id = FontId::monospace(font_size);
    let mut char_indices = text.char_indices();
    let Some((_, first_ch)) = char_indices.next() else {
        return job;
    };

    let mut run_byte_start = 0usize;
    let mut cur_style = cell_styles[0];
    let mut cur_byte_end = first_ch.len_utf8();

    for (char_idx, (byte_idx, ch)) in char_indices.enumerate() {
        let st = cell_styles[char_idx + 1];
        if st != cur_style {
            job.append(
                &text[run_byte_start..byte_idx],
                0.0,
                TextFormat {
                    font_id: font_id.clone(),
                    color: cur_style.0,
                    background: cur_style.1,
                    ..Default::default()
                },
            );
            run_byte_start = byte_idx;
            cur_style = st;
        }
        cur_byte_end = byte_idx + ch.len_utf8();
    }

    if run_byte_start < cur_byte_end {
        job.append(
            &text[run_byte_start..cur_byte_end],
            0.0,
            TextFormat {
                font_id,
                color: cur_style.0,
                background: cur_style.1,
                ..Default::default()
            },
        );
    }

    job
}
