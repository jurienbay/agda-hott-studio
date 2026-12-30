use crate::config::KeyBindings;
use crate::outline::OutlinePicker;
use crate::search::SearchAboutState;
use crate::switcher::FileSwitcher;
use crate::theme::ThemePalette;
use crate::unicode::UnicodeInput;
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, List, ListItem, ListState, Paragraph, Wrap},
    Frame,
};

fn centered_rect(full: Rect, pct_w: u16, pct_h: u16, min_w: u16, min_h: u16) -> Rect {
    let w = (full.width.saturating_mul(pct_w) / 100)
        .max(min_w)
        .min(full.width.saturating_sub(2));
    let h = (full.height.saturating_mul(pct_h) / 100)
        .max(min_h)
        .min(full.height.saturating_sub(2));
    Rect {
        x: full.x + (full.width.saturating_sub(w)) / 2,
        y: full.y + (full.height.saturating_sub(h)) / 2,
        width: w,
        height: h,
    }
}

pub fn draw_unicode_popup(
    f: &mut Frame,
    unicode: &UnicodeInput,
    theme: &ThemePalette,
    editor_area: Rect,
) {
    let matches = unicode.candidates();
    let seq = unicode.active_seq().unwrap_or("");
    let selected = unicode.selected_index();

    let max_visible = 10usize;
    let total = matches.len();
    let window_start = if selected >= max_visible {
        selected + 1 - max_visible
    } else {
        0
    };
    let visible = &matches[window_start..(window_start + max_visible).min(total)];

    let mut lines: Vec<Line<'static>> = Vec::with_capacity(visible.len().max(1));
    if visible.is_empty() {
        lines.push(Line::from(Span::styled(
            "  No matching symbol (Space inserts literal)",
            Style::default().fg(theme.text_muted.ratatui()),
        )));
    } else {
        for (i, entry) in visible.iter().enumerate() {
            let is_sel = window_start + i == selected;
            let row_style = if is_sel {
                Style::default()
                    .fg(theme.bg_base.ratatui())
                    .bg(theme.accent_primary.ratatui())
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(theme.text_primary.ratatui())
            };
            let sym_style = if is_sel {
                row_style
            } else {
                Style::default()
                    .fg(theme.accent_primary.ratatui())
                    .add_modifier(Modifier::BOLD)
            };
            let desc_style = if is_sel {
                row_style
            } else {
                Style::default().fg(theme.text_muted.ratatui())
            };

            lines.push(Line::from(vec![
                Span::styled(format!(" {:<3} ", entry.sym), sym_style),
                Span::styled(format!("\\{:<10} ", entry.seq), row_style),
                Span::styled(format!("{:<26}", entry.desc), desc_style),
            ]));
        }
    }

    let popup_height = (lines.len() as u16 + 2).min(editor_area.height);
    let popup_width = 46u16.min(editor_area.width);
    let popup_area = Rect {
        x: editor_area.x + 1,
        y: editor_area.y + editor_area.height.saturating_sub(popup_height),
        width: popup_width,
        height: popup_height,
    };

    f.render_widget(Clear, popup_area);
    let popup = Paragraph::new(lines).block(
        Block::default()
            .title(format!(
                " HoTT Symbols: \\{} ({}/{}) ",
                seq,
                selected.saturating_add(1).min(total),
                total
            ))
            .borders(Borders::ALL)
            .border_style(Style::default().fg(theme.accent_primary.ratatui()))
            .style(Style::default().bg(theme.bg_base.ratatui())),
    );
    f.render_widget(popup, popup_area);
}

pub fn draw_outline_modal(
    f: &mut Frame,
    outline: &mut OutlinePicker,
    theme: &ThemePalette,
    full_area: Rect,
) {
    let matches = outline.filtered();
    let total = matches.len();
    let selected = outline.state.selected().unwrap_or(0);
    let modal_area = centered_rect(full_area, 70, 60, 50, 10);

    let outer = Block::default()
        .title(format!(
            " Outline / Jump to Lemma ({}/{}) — Enter: Jump | Esc: Close ",
            selected.saturating_add(1).min(total),
            total
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(theme.warning.ratatui()))
        .style(Style::default().bg(theme.bg_base.ratatui()));

    let inner = outer.inner(modal_area);
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(2), Constraint::Min(1)])
        .split(inner);

    f.render_widget(Clear, modal_area);
    f.render_widget(outer, modal_area);

    let filter_bar = Paragraph::new(vec![
        Line::from(vec![
            Span::styled(
                " Filter: ",
                Style::default()
                    .fg(theme.warning.ratatui())
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                outline.query.clone(),
                Style::default().fg(theme.text_primary.ratatui()),
            ),
            Span::styled("▏", Style::default().fg(theme.accent_primary.ratatui())),
        ]),
        Line::from(Span::styled(
            "─".repeat(inner.width as usize),
            Style::default().fg(theme.border.ratatui()),
        )),
    ]);
    f.render_widget(filter_bar, chunks[0]);

    let items: Vec<ListItem<'static>> = if matches.is_empty() {
        vec![ListItem::new(Line::from(Span::styled(
            "  No matching declarations found.",
            Style::default().fg(theme.text_muted.ratatui()),
        )))]
    } else {
        matches
            .iter()
            .map(|item| {
                let kind_style = match item.kind {
                    "data" | "rec" => Style::default()
                        .fg(theme.type_ctor.ratatui())
                        .add_modifier(Modifier::BOLD),
                    "mod" => Style::default().fg(theme.keyword.ratatui()),
                    _ => Style::default().fg(theme.constructor.ratatui()),
                };
                ListItem::new(Line::from(vec![
                    Span::styled(
                        format!(" {:>4} ", item.line_idx + 1),
                        Style::default().fg(theme.text_muted.ratatui()),
                    ),
                    Span::styled(format!("[{:<4}] ", item.kind), kind_style),
                    Span::styled(
                        format!("{} ", item.name),
                        Style::default().fg(theme.text_primary.ratatui()),
                    ),
                    Span::styled(
                        item.detail.clone(),
                        Style::default().fg(theme.text_muted.ratatui()),
                    ),
                ]))
            })
            .collect()
    };

    let list = List::new(items).highlight_style(
        Style::default()
            .fg(theme.bg_base.ratatui())
            .bg(theme.accent_primary.ratatui())
            .add_modifier(Modifier::BOLD),
    );
    f.render_stateful_widget(list, chunks[1], &mut outline.state);
}

pub fn draw_switcher_modal(
    f: &mut Frame,
    switcher: &mut FileSwitcher,
    theme: &ThemePalette,
    full_area: Rect,
) {
    let matches = switcher.filtered();
    let total = matches.len();
    let selected = switcher.state.selected().unwrap_or(0);
    let modal_area = centered_rect(full_area, 65, 55, 48, 10);

    let outer = Block::default()
        .title(format!(
            " Switch or Create Agda Module ({}/{}) — Enter: Open | Esc: Close ",
            selected.saturating_add(1).min(total),
            total
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(theme.accent_primary.ratatui()))
        .style(Style::default().bg(theme.bg_base.ratatui()));

    let inner = outer.inner(modal_area);
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(2), Constraint::Min(1)])
        .split(inner);

    f.render_widget(Clear, modal_area);
    f.render_widget(outer, modal_area);

    let filter_bar = Paragraph::new(vec![
        Line::from(vec![
            Span::styled(
                " File / New Module: ",
                Style::default()
                    .fg(theme.accent_primary.ratatui())
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                switcher.query.clone(),
                Style::default().fg(theme.text_primary.ratatui()),
            ),
            Span::styled("▏", Style::default().fg(theme.accent_primary.ratatui())),
        ]),
        Line::from(Span::styled(
            "─".repeat(inner.width as usize),
            Style::default().fg(theme.border.ratatui()),
        )),
    ]);
    f.render_widget(filter_bar, chunks[0]);

    let items: Vec<ListItem<'static>> = if matches.is_empty() {
        vec![ListItem::new(Line::from(Span::styled(
            "  Press Enter to create & open new .agda module",
            Style::default().fg(theme.success.ratatui()),
        )))]
    } else {
        matches
            .iter()
            .map(|item| {
                let (tag, tag_color) = match (item.is_open, item.is_dirty) {
                    (true, true) => ("[open*]", theme.warning.ratatui()),
                    (true, false) => ("[open] ", theme.accent_primary.ratatui()),
                    (false, _) => ("[disk] ", theme.text_muted.ratatui()),
                };
                ListItem::new(Line::from(vec![
                    Span::styled(format!(" {} ", tag), Style::default().fg(tag_color)),
                    Span::styled(
                        item.path.to_string_lossy().into_owned(),
                        Style::default().fg(theme.text_primary.ratatui()),
                    ),
                ]))
            })
            .collect()
    };

    let list = List::new(items).highlight_style(
        Style::default()
            .fg(theme.bg_base.ratatui())
            .bg(theme.accent_primary.ratatui())
            .add_modifier(Modifier::BOLD),
    );
    f.render_stateful_widget(list, chunks[1], &mut switcher.state);
}

pub fn draw_search_about_modal(
    f: &mut Frame,
    search: &mut SearchAboutState,
    theme: &ThemePalette,
    full_area: Rect,
) {
    let total = search.items.len();
    let modal_area = centered_rect(full_area, 76, 65, 54, 12);

    let status_tag = if search.searching {
        "Searching...".to_string()
    } else if total > 0 {
        format!("{}/{}", search.selected + 1, total)
    } else {
        "0 results".to_string()
    };

    let outer = Block::default()
        .title(format!(
            " Search Library Lemmas ({}) — Enter: Search | Tab: Insert | Esc: Close ",
            status_tag
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(theme.accent_primary.ratatui()))
        .style(Style::default().bg(theme.bg_base.ratatui()));

    let inner = outer.inner(modal_area);
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(2), Constraint::Min(1)])
        .split(inner);

    f.render_widget(Clear, modal_area);
    f.render_widget(outer, modal_area);

    let unicode_hint = search
        .unicode
        .active_seq()
        .map(|s| format!(" (\\{})", s))
        .unwrap_or_default();

    let query_bar = Paragraph::new(vec![
        Line::from(vec![
            Span::styled(
                " About: ",
                Style::default()
                    .fg(theme.accent_primary.ratatui())
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                search.query.clone(),
                Style::default().fg(theme.text_primary.ratatui()),
            ),
            Span::styled("▏", Style::default().fg(theme.accent_primary.ratatui())),
            Span::styled(unicode_hint, Style::default().fg(theme.warning.ratatui())),
        ]),
        Line::from(Span::styled(
            "─".repeat(inner.width as usize),
            Style::default().fg(theme.border.ratatui()),
        )),
    ]);
    f.render_widget(query_bar, chunks[0]);

    if search.items.is_empty() {
        let fallback = Paragraph::new(search.raw_output.as_str())
            .style(Style::default().fg(theme.text_muted.ratatui()))
            .wrap(Wrap { trim: false });
        f.render_widget(fallback, chunks[1]);
    } else {
        let items: Vec<ListItem<'static>> = search
            .items
            .iter()
            .map(|item| {
                ListItem::new(Line::from(vec![
                    Span::styled(
                        format!(" {} ", item.name),
                        Style::default()
                            .fg(theme.accent_primary.ratatui())
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(": ", Style::default().fg(theme.warning.ratatui())),
                    Span::styled(
                        item.signature.clone(),
                        Style::default().fg(theme.text_primary.ratatui()),
                    ),
                ]))
            })
            .collect();

        let mut state = ListState::default();
        state.select(Some(search.selected));
        let list = List::new(items).highlight_style(
            Style::default()
                .fg(theme.bg_base.ratatui())
                .bg(theme.accent_primary.ratatui())
                .add_modifier(Modifier::BOLD),
        );
        f.render_stateful_widget(list, chunks[1], &mut state);
    }
}

pub fn draw_help_modal(f: &mut Frame, keys: &KeyBindings, theme: &ThemePalette, full_area: Rect) {
    let modal_width = 76u16.min(full_area.width.saturating_sub(2));
    let modal_height = 25u16.min(full_area.height.saturating_sub(2));
    let modal_area = Rect {
        x: full_area.x + (full_area.width.saturating_sub(modal_width)) / 2,
        y: full_area.y + (full_area.height.saturating_sub(modal_height)) / 2,
        width: modal_width,
        height: modal_height,
    };

    let cat_style = Style::default()
        .fg(theme.warning.ratatui())
        .add_modifier(Modifier::BOLD);
    let key_style = Style::default()
        .fg(theme.accent_primary.ratatui())
        .add_modifier(Modifier::BOLD);
    let desc_style = Style::default().fg(theme.text_primary.ratatui());
    let div_style = Style::default().fg(theme.border.ratatui());

    let row = |k1: &str, d1: &'static str, k2: &str, d2: &'static str| {
        Line::from(vec![
            Span::styled(format!(" {:<13}", k1), key_style),
            Span::styled(format!("{:<22}", d1), desc_style),
            Span::styled("│ ", div_style),
            Span::styled(format!("{:<13}", k2), key_style),
            Span::styled(d2, desc_style),
        ])
    };

    let tab_pair = format!("{}/{}", keys.prev_buffer, keys.next_buffer);
    let scroll_pair = format!("{}/{}", keys.scroll_goal_up, keys.scroll_goal_down);
    let undo_pair = format!("{}/{}", keys.undo, keys.redo);
    let save_quit = format!("{}/{}", keys.save, keys.quit);

    let lines = vec![
        Line::from(vec![
            Span::styled(format!(" {:<35}", "AGDA & HoTT PROOF TACTICS"), cat_style),
            Span::styled("│ ", div_style),
            Span::styled("FILES, NAVIGATION & MODALS", cat_style),
        ]),
        Line::from(Span::styled(
            "─".repeat(modal_width.saturating_sub(2) as usize),
            div_style,
        )),
        row(&keys.load, "Save & typecheck file", &keys.open_switcher, "Switch / create .agda file"),
        row(&keys.next_goal, "Jump to next {! !} hole", &keys.close_buffer, "Close active file tab"),
        row(&keys.insert_hole, "Insert new {!  !} hole", &tab_pair, "Previous / next file tab"),
        row(&keys.refine, "Refine / give expression", &keys.open_outline, "Jump to lemma / definition"),
        row(&keys.auto_proof, "Auto-proof search (Agsy)", &keys.goto_definition, "Go to definition (stdlib)"),
        row(&keys.case_split, "Case split {! var !}", &keys.search_about, "Search library lemmas"),
        row(&keys.helper_function, "Generate helper signature", &keys.why_in_scope, "Why symbol is in scope"),
        row(&keys.insert_helper, "Insert helper above lemma", &keys.prompt_normalize, "Normalize expression"),
        row(&keys.narrate_goal, "Narrate goal / error", &scroll_pair, "Scroll Goal/Boundary pane"),
        Line::from(""),
        Line::from(vec![
            Span::styled(format!(" {:<35}", "EDITING & CLIPBOARD"), cat_style),
            Span::styled("│ ", div_style),
            Span::styled("HoTT & PHYSICS UNICODE (\\)", cat_style),
        ]),
        Line::from(Span::styled(
            "─".repeat(modal_width.saturating_sub(2) as usize),
            div_style,
        )),
        row("Shift+Arrows", "Extend text selection", "\\to  \\==", "→ (arrow)   ≡ (path eq)"),
        row(&keys.copy, "Copy selection / line", "\\~   \\sq", "∼ (homotopy) □ (box/filler)"),
        row(&keys.cut, "Cut selection", "\\flat \\sharp", "♭ (flat)     ♯ (sharp)"),
        row(&keys.paste, "Paste from clipboard", "\\bigcirc", "◯ (shape / de Rham)"),
        row(&undo_pair, "Undo / Redo (+ reload)", "\\partial \\nabla", "∂ (boundary) ∇ (connection)"),
        row(&keys.toggle_comment, "Toggle -- line comment", &keys.cycle_theme, "Cycle theme preset"),
        row(&save_quit, "Save / Quit (agda-hott-studio.toml)", &keys.about, "About & License info"),
    ];

    f.render_widget(Clear, modal_area);
    let modal = Paragraph::new(lines).block(
        Block::default()
            .title(format!(
                " Agda HoTT TUI — Keybindings ({} or Esc to close) ",
                keys.help
            ))
            .borders(Borders::ALL)
            .border_style(Style::default().fg(theme.warning.ratatui()))
            .style(Style::default().bg(theme.bg_base.ratatui())),
    );
    f.render_widget(modal, modal_area);
}

pub fn draw_about_modal(f: &mut Frame, keys: &KeyBindings, theme: &ThemePalette, full_area: Rect) {
    let modal_width = 64u16.min(full_area.width.saturating_sub(2));
    let modal_height = 14u16.min(full_area.height.saturating_sub(2));
    let modal_area = Rect {
        x: full_area.x + (full_area.width.saturating_sub(modal_width)) / 2,
        y: full_area.y + (full_area.height.saturating_sub(modal_height)) / 2,
        width: modal_width,
        height: modal_height,
    };

    let version = env!("CARGO_PKG_VERSION");
    let authors = option_env!("CARGO_PKG_AUTHORS")
        .filter(|s| !s.is_empty())
        .unwrap_or("Edward <nobody@example.com>");
    let license = option_env!("CARGO_PKG_LICENSE")
        .filter(|s| !s.is_empty())
        .unwrap_or("AGPL");

    let label_style = Style::default()
        .fg(theme.warning.ratatui())
        .add_modifier(Modifier::BOLD);
    let val_style = Style::default().fg(theme.text_primary.ratatui());
    let accent_style = Style::default()
        .fg(theme.accent_primary.ratatui())
        .add_modifier(Modifier::BOLD);
    let dim_style = Style::default().fg(theme.text_muted.ratatui());

    let lines = vec![
        Line::from(vec![
            Span::styled("  Loki — ", accent_style),
            Span::styled(
                format!("Agda HoTT Studio v{}", version),
                Style::default()
                    .fg(theme.text_primary.ratatui())
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(Span::styled(
            "  Interactive Cubical Agda, HoTT & Synthetic Diff. Geometry",
            dim_style,
        )),
        Line::from(Span::styled(
            "─".repeat(modal_width.saturating_sub(2) as usize),
            dim_style,
        )),
        Line::from(vec![
            Span::styled("  Author(s):  ", label_style),
            Span::styled(authors, val_style),
        ]),
        Line::from(vec![
            Span::styled("  License:    ", label_style),
            Span::styled(license, val_style),
        ]),
        Line::from(vec![
            Span::styled("  Backend:    ", label_style),
            Span::styled("agda --interaction-json", val_style),
        ]),
        Line::from(vec![
            Span::styled("  Manuals:    ", label_style),
            Span::styled("man 1 agda-hott-studio | man 7 agda-hott-tutorial", val_style),
        ]),
        Line::from(""),
        Line::from(Span::styled(
            "  Copyright (c) 2026 Agda HoTT Studio Contributors",
            dim_style,
        )),
        Line::from(Span::styled(
            "  Released under the AGPL License.",
            dim_style,
        )),
    ];

    f.render_widget(Clear, modal_area);
    let modal = Paragraph::new(lines).block(
        Block::default()
            .title(format!(" About ({} or Esc to close) ", keys.about))
            .borders(Borders::ALL)
            .border_style(Style::default().fg(theme.accent_primary.ratatui()))
            .style(Style::default().bg(theme.bg_base.ratatui())),
    );
    f.render_widget(modal, modal_area);
}

pub fn draw_collab_modal(
    f: &mut Frame,
    session: &crate::collab::CollabSession,
    following_peer: Option<u64>,
    theme: &ThemePalette,
    full_area: Rect,
) {
    let modal_area = centered_rect(full_area, 72, 60, 52, 12);

    let (status_txt, status_col) = if session.connected {
        ("● Connected (CRDT + Live Ink active)", theme.success.ratatui())
    } else {
        ("● Disconnected from relay", theme.error.ratatui())
    };

    let mut lines = vec![
        Line::from(vec![
            Span::styled(" Connection: ", Style::default().fg(theme.warning.ratatui()).add_modifier(Modifier::BOLD)),
            Span::styled(status_txt, Style::default().fg(status_col).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(vec![
            Span::styled(" Endpoint:   ", Style::default().fg(theme.warning.ratatui()).add_modifier(Modifier::BOLD)),
            Span::styled(&session.endpoint_label, Style::default().fg(theme.text_primary.ratatui())),
        ]),
        Line::from(vec![
            Span::styled(" Identity:   ", Style::default().fg(theme.warning.ratatui()).add_modifier(Modifier::BOLD)),
            Span::styled(
                format!("{} (ID {:04x})", session.peer_name, session.peer_id & 0xFFFF),
                Style::default().fg(theme.text_primary.ratatui()),
            ),
        ]),
        Line::from(Span::styled("─".repeat(modal_area.width.saturating_sub(2) as usize), Style::default().fg(theme.border.ratatui()))),
        Line::from(vec![
            Span::styled(" Invite:     ", Style::default().fg(theme.accent_primary.ratatui()).add_modifier(Modifier::BOLD)),
            Span::styled(&session.invite_cmd, Style::default().fg(theme.text_primary.ratatui())),
        ]),
        Line::from(Span::styled("─".repeat(modal_area.width.saturating_sub(2) as usize), Style::default().fg(theme.border.ratatui()))),
        Line::from(Span::styled(
            format!(" Connected Peers ({}):", session.peers.len() + 1),
            Style::default().fg(theme.warning.ratatui()).add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            format!("   • {} (you)", session.peer_name),
            Style::default().fg(theme.text_primary.ratatui()),
        )),
    ];

    for (&pid, peer) in &session.peers {
        let peer_col = ratatui::style::Color::Rgb(peer.color[0], peer.color[1], peer.color[2]);
        let goal_info = match peer.active_goal {
            Some(g) => format!("working in ?{}", g),
            None => format!("char {}", peer.cursor_char),
        };
        let follow_tag = if following_peer == Some(pid) { " [Following]" } else { "" };
        lines.push(Line::from(vec![
            Span::styled(
                format!("   • {} ({:04x}) — {}{}", peer.name, pid & 0xFFFF, goal_info, follow_tag),
                Style::default().fg(peer_col).add_modifier(Modifier::BOLD),
            ),
        ]));
    }

    f.render_widget(Clear, modal_area);
    let modal = Paragraph::new(lines)
        .wrap(Wrap { trim: false })
        .block(
            Block::default()
                .title(" 🌐 Collaborative Blackboard Status (Esc to close) ")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(theme.accent_primary.ratatui()))
                .style(Style::default().bg(theme.bg_base.ratatui())),
        );
    f.render_widget(modal, modal_area);
}
