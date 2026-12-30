mod modals;

use crate::app::App;
use crate::theme::ThemePalette;
use ratatui::{
    layout::{Constraint, Direction, Layout, Margin, Position, Rect},
    style::{Color, Modifier, Style},
    symbols::Marker,
    text::{Line, Span},
    widgets::{
        canvas::{Canvas, Line as CanvasLine},
        Block, Borders, Paragraph, Scrollbar, ScrollbarOrientation, ScrollbarState, Wrap,
    },
    Frame,
};

fn map_highlight_style(style: Style, theme: &ThemePalette) -> Style {
    let map_color = |c: Color| match c {
        Color::Black => theme.bg_base.ratatui(),
        Color::Red | Color::LightRed => theme.error.ratatui(),
        Color::Green | Color::LightGreen => theme.constructor.ratatui(),
        Color::Yellow | Color::LightYellow => theme.operator.ratatui(),
        Color::Blue | Color::LightBlue => theme.type_ctor.ratatui(),
        Color::Magenta | Color::LightMagenta => theme.keyword.ratatui(),
        Color::Cyan | Color::LightCyan => theme.function.ratatui(),
        Color::Gray | Color::White => theme.text_primary.ratatui(),
        Color::DarkGray => theme.comment.ratatui(),
        other => other,
    };

    let mut mapped = style;
    if let Some(fg) = style.fg {
        mapped = mapped.fg(map_color(fg));
    }
    if let Some(bg) = style.bg {
        mapped = mapped.bg(map_color(bg));
    }
    mapped
}

pub fn draw_ui(f: &mut Frame, app: &mut App) {
    let theme = app.theme;

    let root = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(1), Constraint::Length(1)])
        .split(f.area());

    let (editor_pct, side_pct) = if app.keys.font_size >= 18.0 {
        (55, 45)
    } else if app.keys.font_size <= 12.0 {
        (68, 32)
    } else {
        (60, 40)
    };

    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(editor_pct),
            Constraint::Percentage(side_pct),
        ])
        .split(root[0]);

    let left = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1), Constraint::Min(1)])
        .split(cols[0]);

    let right = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(65), Constraint::Percentage(35)])
        .split(cols[1]);

    draw_buffer_tabs(f, app, left[0]);

    let editor_area = if app.sketchpad.open {
        let editor_split = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(5), Constraint::Length(11)])
            .split(left[1]);
        draw_editor_pane(f, app, editor_split[0]);
        draw_tui_sketchpad(f, app, editor_split[1]);
        editor_split[0]
    } else {
        draw_editor_pane(f, app, left[1]);
        left[1]
    };

    // Top-Right: Goal & Cubical Boundaries + Scrollbar
    let goal_title = if app.goal_scroll > 0 {
        format!(" Goal & Cubical Boundaries (↑{} Alt+↑/↓) ", app.goal_scroll)
    } else {
        " Goal & Cubical Boundaries (Alt+↑/↓) ".to_string()
    };
    let goal_lines = app.goal_display.lines().count().max(1);
    f.render_widget(
        Paragraph::new(app.goal_display.as_str())
            .style(
                Style::default()
                    .fg(theme.text_primary.ratatui())
                    .bg(theme.bg_base.ratatui()),
            )
            .block(
                Block::default()
                    .title(goal_title)
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(theme.accent_primary.ratatui())),
            )
            .wrap(Wrap { trim: false })
            .scroll((app.goal_scroll, 0)),
        right[0],
    );

    let goal_inner_h = right[0].height.saturating_sub(2) as usize;
    if goal_lines > goal_inner_h {
        let mut goal_sb_state = ScrollbarState::new(goal_lines.saturating_sub(goal_inner_h))
            .position(app.goal_scroll as usize);
        f.render_stateful_widget(
            Scrollbar::new(ScrollbarOrientation::VerticalRight)
                .begin_symbol(Some("▲"))
                .end_symbol(Some("▼"))
                .track_symbol(Some("│"))
                .thumb_symbol("█")
                .thumb_style(Style::default().fg(theme.accent_primary.ratatui()))
                .track_style(Style::default().fg(theme.border.ratatui())),
            right[0].inner(Margin {
                vertical: 1,
                horizontal: 0,
            }),
            &mut goal_sb_state,
        );
    }

    // Bottom-Right: Normalizer / Type Inference / Errors + Clickable Error Jump Badge
    let (scratch_title, scratch_border) = if let Some(first) = app.error_spans.first() {
        (
            Line::from(vec![
                Span::raw(" Normalizer / Type Inference / Errors "),
                Span::styled(
                    format!(" [⚠ Click to Jump Ln {}, Col {}] ", first.line, first.col_start),
                    Style::default()
                        .fg(theme.bg_base.ratatui())
                        .bg(theme.error.ratatui())
                        .add_modifier(Modifier::BOLD),
                ),
                Span::raw(" "),
            ]),
            Style::default().fg(theme.error.ratatui()),
        )
    } else {
        (
            Line::from(" Normalizer / Type Inference / Errors "),
            Style::default().fg(theme.border.ratatui()),
        )
    };

    f.render_widget(
        Paragraph::new(app.scratch_display.as_str())
            .style(
                Style::default()
                    .fg(theme.text_primary.ratatui())
                    .bg(theme.bg_base.ratatui()),
            )
            .block(
                Block::default()
                    .title(scratch_title)
                    .borders(Borders::ALL)
                    .border_style(scratch_border),
            )
            .wrap(Wrap { trim: false }),
        right[1],
    );

    draw_bottom_bar(f, app, root[1]);

    // Render any active popup or modal overlay
    let active_unicode = app
        .prompt
        .as_ref()
        .map(|p| &p.unicode)
        .filter(|u| u.is_active())
        .unwrap_or(&app.unicode);

    if active_unicode.is_active() {
        modals::draw_unicode_popup(f, active_unicode, &theme, editor_area);
    }
    if let Some(ref mut outline) = app.outline {
        modals::draw_outline_modal(f, outline, &theme, f.area());
    }
    if let Some(ref mut switcher) = app.switcher {
        modals::draw_switcher_modal(f, switcher, &theme, f.area());
    }
    if let Some(ref mut search) = app.search_about {
        modals::draw_search_about_modal(f, search, &theme, f.area());
    }
    if app.show_help {
        modals::draw_help_modal(f, &app.keys, &theme, f.area());
    }
    if app.show_about {
        modals::draw_about_modal(f, &app.keys, &theme, f.area());
    }
    if app.show_collab {
        if let Some(ref session) = app.collab {
            modals::draw_collab_modal(f, session, app.following_peer, &theme, f.area());
        }
    }
}

fn draw_buffer_tabs(f: &mut Frame, app: &App, area: Rect) {
    let theme = app.theme;
    let mut spans = Vec::with_capacity(app.buffers.len() * 2 + 3);
    for (buf, is_active) in app.buffers.iter_tabs() {
        let dirty = if buf.dirty { "*" } else { "" };
        let style = if is_active {
            Style::default()
                .fg(theme.bg_base.ratatui())
                .bg(theme.accent_primary.ratatui())
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default()
                .fg(theme.text_muted.ratatui())
                .bg(theme.bg_surface.ratatui())
        };
        spans.push(Span::styled(
            format!(" {}{} ", buf.display_name(), dirty),
            style,
        ));
        spans.push(Span::styled(" ", Style::default()));
    }

    let pad_style = if app.sketchpad.open {
        Style::default()
            .fg(theme.bg_base.ratatui())
            .bg(theme.accent_primary.ratatui())
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default()
            .fg(theme.accent_primary.ratatui())
            .bg(theme.bg_surface.ratatui())
    };
    spans.push(Span::styled(
        format!(" [✍ Pad ({})] ", app.keys.toggle_sketchpad),
        pad_style,
    ));

    spans.push(Span::styled(
        format!(" [🎨 {}] ", theme.name),
        Style::default()
            .fg(theme.accent_secondary.ratatui())
            .bg(theme.bg_surface.ratatui()),
    ));

    if let Some(ref session) = app.collab {
        let (dot, badge_bg, badge_fg) = if session.connected {
            ("🟢", theme.hole_bg.ratatui(), theme.success.ratatui())
        } else {
            ("🔴", theme.error.ratatui(), theme.bg_base.ratatui())
        };
        spans.push(Span::styled(" ", Style::default()));
        spans.push(Span::styled(
            format!(" {} ({} online) ", dot, session.peers.len() + 1),
            Style::default()
                .fg(badge_fg)
                .bg(badge_bg)
                .add_modifier(Modifier::BOLD),
        ));
     }

    f.render_widget(
        Paragraph::new(Line::from(spans)).style(Style::default().bg(theme.bg_base.ratatui())),
        area,
    );
}

fn draw_bottom_bar(f: &mut Frame, app: &App, area: Rect) {
    let theme = app.theme;
    let modal_open = app.outline.is_some()
        || app.switcher.is_some()
        || app.search_about.is_some()
        || app.show_help
        || app.show_about;
    if let Some(ref prompt) = app.prompt {
        let scope = match app.buffers.active().goals.active_goal_id {
            Some(id) => format!(" [in ?{}]", id),
            None => " [toplevel]".to_string(),
        };
        let hint = prompt
            .unicode
            .active_seq()
            .map(|s| format!(" (\\{})", s))
            .unwrap_or_default();
        let prefix = format!("{}{}: ", prompt.label(), scope);
        let full = format!("{}{}{}", prefix, prompt.input, hint);

        f.render_widget(
            Paragraph::new(Line::from(Span::styled(
                full,
                Style::default()
                    .fg(theme.bg_base.ratatui())
                    .bg(theme.accent_primary.ratatui())
                    .add_modifier(Modifier::BOLD),
            ))),
            area,
        );
        if !modal_open {
            let x = area.x + (prefix.chars().count() + prompt.input.chars().count()) as u16;
            f.set_cursor_position(Position::new(
                x.min(area.x + area.width.saturating_sub(1)),
                area.y,
            ));
        }
    } else {
        let (line, col) = app.buffers.active().cursor_line_col();
        let total_lines = app.buffers.active().rope.len_lines().max(1);
        let text = match app.unicode.active_seq() {
            Some(seq) => format!("Unicode input: \\{}", seq),
            None => format!(
                "Ln {}/{}, Col {} | {}",
                line + 1,
                total_lines,
                col + 1,
                app.status_msg
            ),
        };
        f.render_widget(
            Paragraph::new(Line::from(Span::styled(
                text,
                Style::default()
                    .fg(theme.text_primary.ratatui())
                    .bg(theme.bg_surface.ratatui()),
            ))),
            area,
        );
    }
}

fn draw_editor_pane(f: &mut Frame, app: &mut App, area: Rect) {
    let theme = app.theme;
    let compact = app.keys.font_size <= 12.0;
    let gutter_width: u16 = if compact { 4 } else { 6 };
    let inner_height = area.height.saturating_sub(2) as usize;
    let viewport_width = area.width.saturating_sub(2 + gutter_width) as usize;

    app.buffers
        .active_mut()
        .ensure_cursor_visible(inner_height, viewport_width);

    let buf = app.buffers.active();
    let (cursor_line, cursor_col) = buf.cursor_line_col();
    let total_lines = buf.rope.len_lines();
    let end_line = (buf.scroll_offset + inner_height).min(total_lines);
    let mut visible_lines = Vec::with_capacity(end_line.saturating_sub(buf.scroll_offset));

    for idx in buf.scroll_offset..end_line {
        let raw = buf.rope.line(idx).to_string();
        let clean = raw.trim_end_matches(&['\r', '\n'][..]);
        let is_cur = idx == cursor_line;
        let num_style = if is_cur {
            Style::default()
                .fg(theme.warning.ratatui())
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(theme.comment.ratatui())
        };
        let base_style = if is_cur {
            Style::default()
                .fg(theme.text_primary.ratatui())
                .bg(theme.bg_surface.ratatui())
        } else {
            Style::default()
                .fg(theme.text_primary.ratatui())
                .bg(theme.bg_base.ratatui())
        };

        let line_num = if compact {
            format!("{:>3}│", idx + 1)
        } else {
            format!("{:>4} │", idx + 1)
        };
        let mut spans = vec![Span::styled(line_num, num_style)];
        spans.extend(style_line_window(
            app,
            clean,
            buf.rope.line_to_char(idx),
            base_style,
            buf.h_scroll,
            viewport_width,
        ));
        visible_lines.push(Line::from(spans));
    }

    let dirty = if buf.dirty { " [modified]" } else { "" };
    let title = if buf.h_scroll > 0 {
        format!(
            " {}{} [col +{}] ",
            buf.file_path.display(),
            dirty,
            buf.h_scroll
        )
    } else {
        format!(" {}{} ", buf.file_path.display(), dirty)
    };
    f.render_widget(
        Paragraph::new(visible_lines)
            .style(Style::default().bg(theme.bg_base.ratatui()))
            .block(
                Block::default()
                    .title(title)
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(theme.border.ratatui())),
            ),
        area,
    );

    // Render vertical scrollbar on the right border when the file exceeds one page
    if total_lines > inner_height && inner_height > 0 {
        let scrollable_range = total_lines.saturating_sub(inner_height);
        let mut sb_state =
            ScrollbarState::new(scrollable_range).position(buf.scroll_offset.min(scrollable_range));
        f.render_stateful_widget(
            Scrollbar::new(ScrollbarOrientation::VerticalRight)
                .begin_symbol(Some("▲"))
                .end_symbol(Some("▼"))
                .track_symbol(Some("│"))
                .thumb_symbol("█")
                .thumb_style(Style::default().fg(theme.accent_primary.ratatui()))
                .track_style(Style::default().fg(theme.border.ratatui())),
            area.inner(Margin {
                vertical: 1,
                horizontal: 0,
            }),
            &mut sb_state,
        );
    }

    let modal_open = app.outline.is_some()
        || app.switcher.is_some()
        || app.search_about.is_some()
        || app.show_help
        || app.show_about;
    if app.prompt.is_none()
        && !modal_open
        && cursor_line >= buf.scroll_offset
        && cursor_line < end_line
    {
        let screen_y = area.y + 1 + (cursor_line - buf.scroll_offset) as u16;
        let display_col: usize = buf
            .rope
            .line(cursor_line)
            .chars()
            .take(cursor_col)
            .map(|c| if c == '\t' { 4 } else { 1 })
            .sum();
        let rel_col = display_col.saturating_sub(buf.h_scroll);
        let screen_x = (area.x + 1 + gutter_width + rel_col as u16)
            .min(area.x + area.width.saturating_sub(2));
        f.set_cursor_position(Position::new(screen_x, screen_y));
    }
}

fn style_line_window(
    app: &App,
    clean_line: &str,
    line_start: usize,
    base_style: Style,
    h_scroll: usize,
    viewport_width: usize,
) -> Vec<Span<'static>> {
    let theme = app.theme;
    let len = clean_line.chars().count();
    if len == 0 || viewport_width == 0 {
        return vec![Span::styled(String::new(), base_style)];
    }

    let line_end = line_start + len;
    let buf = app.buffers.active();
    let mut styles = vec![base_style; len];

    // 1. Semantic syntax highlighting mapped through active theme
    for hl in buf
        .highlighter
        .spans
        .iter()
        .skip_while(|hl| hl.range.end <= line_start)
        .take_while(|hl| hl.range.start < line_end)
    {
        let s = hl.range.start.saturating_sub(line_start);
        let e = (hl.range.end - line_start).min(len);
        let themed = map_highlight_style(hl.style, &theme);
        for st in &mut styles[s..e] {
            *st = base_style.patch(themed);
        }
    }

    // 2. Active selection highlight
    if let Some((sel_s, sel_e)) = buf.selection_range()
        && sel_e > line_start
        && sel_s < line_end
    {
        let s = sel_s.saturating_sub(line_start);
        let e = (sel_e - line_start).min(len);
        let sel_style = Style::default()
            .fg(theme.bg_base.ratatui())
            .bg(theme.type_ctor.ratatui())
            .add_modifier(Modifier::BOLD);
        styles[s..e].fill(sel_style);
    }

    // 3. `{! !}` goal highlight
    let active_goal = Style::default()
        .fg(theme.bg_base.ratatui())
        .bg(theme.accent_primary.ratatui())
        .add_modifier(Modifier::BOLD);
    let inactive_goal = Style::default()
        .fg(theme.hole_fg.ratatui())
        .bg(theme.hole_bg.ratatui())
        .add_modifier(Modifier::BOLD);

    for goal in buf
        .goals
        .goals
        .iter()
        .skip_while(|g| g.range.end <= line_start)
        .take_while(|g| g.range.start < line_end)
    {
        let s = goal.range.start.saturating_sub(line_start);
        let e = (goal.range.end - line_start).min(len);
        let g_style = if buf.goals.active_goal_id == Some(goal.id) {
            active_goal
        } else {
            inactive_goal
        };
        styles[s..e].fill(g_style);
    }

    // 3b. Compiler error underlines
    let err_style = Style::default()
        .fg(theme.error.ratatui())
        .add_modifier(Modifier::UNDERLINED | Modifier::BOLD);
    for err in app.error_char_ranges() {
        if err.end > line_start && err.start < line_end {
            let s = err.start.saturating_sub(line_start);
            let e = (err.end - line_start).min(len);
            for st in &mut styles[s..e] {
                *st = st.patch(err_style);
            }
        }
    }

    // 4. Expand tabs and slice to horizontal viewport window without panicking
    let cells: Vec<(char, Style)> = clean_line
        .chars()
        .zip(styles)
        .flat_map(|(ch, st)| {
            let count = if ch == '\t' { 4 } else { 1 };
            let glyph = if ch == '\t' { ' ' } else { ch };
            std::iter::repeat_n((glyph, st), count)
        })
        .collect();

    let start = h_scroll.min(cells.len());
    let end = (start + viewport_width).min(cells.len());
    let window = cells.get(start..end).unwrap_or_default();

    if window.is_empty() {
        return vec![Span::styled(String::new(), base_style)];
    }

    // 5. Group consecutive cells sharing the same style via `chunk_by`
    window
        .chunk_by(|a, b| a.1 == b.1)
        .filter_map(|run| {
            let &(_, style) = run.first()?;
            let text: String = run.iter().map(|&(ch, _)| ch).collect();
            Some(Span::styled(text, style))
        })
        .collect()
}

fn draw_tui_sketchpad(f: &mut Frame, app: &App, area: Rect) {
    let theme = app.theme;
    let mut title_spans = vec![Span::styled(
        " ✍ Pen Pad ",
        Style::default()
            .fg(theme.accent_primary.ratatui())
            .add_modifier(Modifier::BOLD),
    )];

    if app.sketchpad.tokens.is_empty() {
        title_spans.push(Span::styled(
            "(write left-to-right; Enter: Insert All | Ctrl+Z/Y: Undo/Redo | Esc: Close) ",
            Style::default().fg(theme.text_muted.ratatui()),
        ));
    } else {
        let preview: String = app
            .sketchpad
            .tokens
            .iter()
            .map(|t| t.chosen.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        title_spans.push(Span::styled(
            format!(" [⏎ Insert: {}] ", preview),
            Style::default()
                .fg(theme.bg_base.ratatui())
                .bg(theme.success.ratatui())
                .add_modifier(Modifier::BOLD),
        ));
        title_spans.push(Span::styled(
            " [Clear] ",
            Style::default().fg(theme.warning.ratatui()),
        ));
    }

    let ink_local = theme.ink_local.ratatui();
    let ink_active = theme.ink_active.ratatui();

    let canvas = Canvas::default()
        .background_color(theme.bg_base.ratatui())
        .block(
            Block::default()
                .title(Line::from(title_spans))
                .borders(Borders::ALL)
                .border_style(Style::default().fg(theme.accent_primary.ratatui())),
        )
        .marker(Marker::Braille)
        .x_bounds([0.0, 1.0])
        .y_bounds([0.0, 1.0])
        .paint(|ctx| {
            for stroke in &app.sketchpad.strokes {
                for win in stroke.windows(2) {
                    ctx.draw(&CanvasLine {
                        x1: win[0].x as f64,
                        y1: (1.0 - win[0].y) as f64,
                        x2: win[1].x as f64,
                        y2: (1.0 - win[1].y) as f64,
                        color: ink_local,
                    });
                }
            }
            for win in app.sketchpad.active_stroke.windows(2) {
                ctx.draw(&CanvasLine {
                    x1: win[0].x as f64,
                    y1: (1.0 - win[0].y) as f64,
                    x2: win[1].x as f64,
                    y2: (1.0 - win[1].y) as f64,
                    color: ink_active,
                });
            }
        });

    f.render_widget(canvas, area);
}
