use crate::buffer::BufferState;
use eframe::egui::{text::LayoutJob, Color32, FontId, TextFormat};
use ratatui::style::Color as RColor;

fn map_ratatui_color(c: RColor) -> Color32 {
    match c {
        RColor::Black => Color32::from_rgb(18, 22, 30),
        RColor::Red | RColor::LightRed => Color32::from_rgb(243, 139, 168),
        RColor::Green | RColor::LightGreen => Color32::from_rgb(166, 227, 161),
        RColor::Yellow | RColor::LightYellow => Color32::from_rgb(249, 226, 175),
        RColor::Blue | RColor::LightBlue => Color32::from_rgb(137, 180, 250),
        RColor::Magenta | RColor::LightMagenta => Color32::from_rgb(203, 166, 247),
        RColor::Cyan | RColor::LightCyan => Color32::from_rgb(137, 220, 235),
        RColor::Gray => Color32::from_rgb(186, 194, 222),
        RColor::DarkGray => Color32::from_rgb(108, 112, 134),
        RColor::White => Color32::from_rgb(205, 214, 244),
        RColor::Rgb(r, g, b) => Color32::from_rgb(r, g, b),
        _ => Color32::from_rgb(205, 214, 244),
    }
}

/// Builds an `egui::text::LayoutJob` from the buffer's semantic highlights and `{! !}` goals.
pub fn build_highlighted_job(text: &str, buf: &BufferState, font_size: f32) -> LayoutJob {
    let mut job = LayoutJob::default();
    let char_len = text.chars().count();
    if char_len == 0 {
        return job;
    }

    let default_fg = Color32::from_rgb(205, 214, 244);
    let mut cell_styles: Vec<(Color32, Color32)> = vec![(default_fg, Color32::TRANSPARENT); char_len];

    // 1. Apply Agda semantic highlighting spans
    for hl in &buf.highlighter.spans {
        let s = hl.range.start.min(char_len);
        let e = hl.range.end.min(char_len);
        if s >= e {
            continue;
        }
        let fg = hl.style.fg.map(map_ratatui_color).unwrap_or(default_fg);
        let bg = hl
            .style
            .bg
            .map(map_ratatui_color)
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
            (Color32::from_rgb(18, 22, 30), Color32::from_rgb(137, 220, 235))
        } else {
            (Color32::from_rgb(137, 220, 235), Color32::from_rgb(26, 56, 72))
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
