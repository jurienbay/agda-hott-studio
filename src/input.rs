use crate::agda::AgdaClient;
use crate::app::{App, AppEffect, PromptKind};
use crate::config::EditorAction;
use crate::sketchpad::StrokeFinishOutcome;
use crate::switcher::resolve_switcher_target;
use anyhow::Result;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use std::path::PathBuf;

pub async fn switch_agda_target(agda: &mut AgdaClient, app: &mut App, path: PathBuf) -> Result<()> {
    agda.set_file(&path)?;
    app.all_goals_summary.clear();
    app.error_spans.clear();
    app.goal_display = format!("Loading {}...", path.display());
    app.status_msg = format!("Switched to {} — typechecking...", path.display());
    agda.load().await?;
    Ok(())
}

/// Maps a vertical track click/drag row onto a `0..=max_scroll` offset.
fn scrollbar_track_position(
    mouse_row: u16,
    track_top: u16,
    track_height: u16,
    max_scroll: usize,
) -> usize {
    if max_scroll == 0 || track_height <= 1 {
        return 0;
    }
    let rel = mouse_row
        .saturating_sub(track_top)
        .min(track_height.saturating_sub(1)) as usize;
    let denom = (track_height - 1) as usize;
    (rel.saturating_mul(max_scroll) + denom / 2) / denom
}

pub async fn handle_mouse_event(
    mouse: MouseEvent,
    term_w: u16,
    term_h: u16,
    app: &mut App,
    agda: &mut AgdaClient,
) -> Result<()> {
    if app.show_help
        || app.show_about
        || app.show_collab
        || app.search_about.is_some()
        || app.outline.is_some()
        || app.switcher.is_some()
        || app.prompt.is_some()
    {
        return Ok(());
    }

    let editor_pct = if app.keys.font_size >= 18.0 {
        55
    } else if app.keys.font_size <= 12.0 {
        68
    } else {
        60
    };
    let editor_right_edge = (term_w.saturating_mul(editor_pct)) / 100;

    // 0. Pen Scratchpad Drawer (`Alt+D`) mouse/stylus drawing & top-bar action clicks
    let pad_top = term_h.saturating_sub(12);
    if app.sketchpad.open
        && mouse.column < editor_right_edge
        && mouse.row >= pad_top
        && mouse.row + 1 < term_h
    {
        if mouse.row == pad_top && matches!(mouse.kind, MouseEventKind::Down(MouseButton::Left)) {
            if !app.sketchpad.tokens.is_empty() {
                let preview_len: usize = app
                    .sketchpad
                    .tokens
                    .iter()
                    .map(|t| t.chosen.chars().count())
                    .sum::<usize>()
                    + app.sketchpad.tokens.len().saturating_sub(1);
                let insert_end = (12 + 12 + preview_len) as u16;
                if mouse.column >= 12 && mouse.column < insert_end {
                    if let Some(expr) = app.sketchpad.commit_all_tokens() {
                        app.buffers.active_mut().insert_text(&expr);
                        sync_goal_under_cursor(app, agda).await?;
                    }
                } else if mouse.column >= insert_end {
                    app.sketchpad.clear();
                    if let Some(ref session) = app.collab {
                        session.broadcast_clear_pad();
                    }
                }
            }
            return Ok(());
        }

        let inner_w = editor_right_edge.saturating_sub(2).max(1) as f32;
        let inner_h = 9.0f32;
        let nx = (mouse.column.saturating_sub(1) as f32) / inner_w;
        let ny = (mouse.row.saturating_sub(pad_top + 1) as f32) / inner_h;

        match mouse.kind {
            MouseEventKind::Down(MouseButton::Left) | MouseEventKind::Drag(MouseButton::Left) => {
                app.sketchpad.push_point(nx, ny, 0.75);
                if let Some(ref session) = app.collab {
                    session.broadcast_live_ink(app.sketchpad.current_stroke_tuples());
                }
            }
            MouseEventKind::Down(MouseButton::Right) | MouseEventKind::Drag(MouseButton::Right) => {
                let erased = app.sketchpad.erase_at(nx, ny, 0.05);
                if erased > 0 {
                    app.status_msg = format!("Erased {} stroke(s) ⌫", erased);
                }
            }
            MouseEventKind::Up(MouseButton::Left) => {
                match app.sketchpad.finish_stroke() {
                    StrokeFinishOutcome::Committed(tuples) => {
                        if let Some(ref session) = app.collab {
                            session.broadcast_commit_stroke(tuples);
                        }
                    }
                    StrokeFinishOutcome::Erased(count) => {
                        app.status_msg = format!("Erased {} stroke(s) ⌫", count);
                    }
                    StrokeFinishOutcome::Ignored => {}
                }
            }
            _ => {}
        }
        return Ok(());
    }

    let editor_bottom_edge = if app.sketchpad.open {
        pad_top
    } else {
        term_h.saturating_sub(1)
    };
    let in_editor =
        mouse.column < editor_right_edge && mouse.row >= 1 && mouse.row < editor_bottom_edge;
    let visible_h = editor_bottom_edge.saturating_sub(3) as usize;

    match mouse.kind {
        MouseEventKind::ScrollUp => {
            if in_editor {
                app.buffers.active_mut().scroll_viewport(-3, visible_h);
                sync_goal_under_cursor(app, agda).await?;
            } else {
                app.goal_scroll = app.goal_scroll.saturating_sub(3);
            }
        }
        MouseEventKind::ScrollDown => {
            if in_editor {
                app.buffers.active_mut().scroll_viewport(3, visible_h);
                sync_goal_under_cursor(app, agda).await?;
            } else {
                app.goal_scroll = app.goal_scroll.saturating_add(3);
            }
        }
        MouseEventKind::Down(MouseButton::Left) | MouseEventKind::Drag(MouseButton::Left) => {
            let is_click = matches!(mouse.kind, MouseEventKind::Down(MouseButton::Left));

            // 1. Click on top buffer tab bar (`row == 0`)
            if is_click && mouse.row == 0 && mouse.column < editor_right_edge {
                let mut x = 0u16;
                let mut clicked_path = None;
                for (buf, is_active) in app.buffers.iter_tabs() {
                    let dirty_len = usize::from(buf.dirty);
                    let tab_w = (buf.display_name().chars().count() + 2 + dirty_len) as u16;
                    if mouse.column >= x && mouse.column < x + tab_w {
                        if !is_active {
                            clicked_path = Some(buf.file_path.clone());
                        }
                        break;
                    }
                    x += tab_w + 1;
                }
                if let Some(path) = clicked_path {
                    if app.buffers.active().dirty {
                        app.buffers.active_mut().save()?;
                    }
                    if let Ok(opened) = app.buffers.open_or_switch(path) {
                        switch_agda_target(agda, app, opened).await?;
                    }
                } else if app.collab.is_some() && mouse.column >= x {
                    app.show_collab = !app.show_collab;
                }
                return Ok(());
            }

            // 2. Click or drag on the Editor right-border scrollbar
            if editor_right_edge > 0
                && mouse.column == editor_right_edge - 1
                && mouse.row >= 2
                && mouse.row + 1 < editor_bottom_edge
            {
                let track_h = editor_bottom_edge.saturating_sub(3);
                let buf = app.buffers.active_mut();
                let max_scroll = buf.rope.len_lines().saturating_sub(visible_h);
                let target = scrollbar_track_position(mouse.row, 2, track_h, max_scroll);
                buf.set_scroll_offset(target, visible_h);
                sync_goal_under_cursor(app, agda).await?;
                return Ok(());
            }

            // 3. Click or drag on the Goal & Cubical Boundaries right-border scrollbar
            let main_h = term_h.saturating_sub(1);
            let goal_pane_h = (main_h.saturating_mul(65)) / 100;
            if term_w > 0
                && mouse.column == term_w - 1
                && mouse.row >= 1
                && mouse.row + 1 < goal_pane_h
            {
                let track_h = goal_pane_h.saturating_sub(2);
                let goal_lines = app.goal_display.lines().count();
                let max_scroll = goal_lines.saturating_sub(track_h as usize);
                app.goal_scroll =
                    scrollbar_track_position(mouse.row, 1, track_h, max_scroll) as u16;
                return Ok(());
            }

            // 3b. Click on Bottom-Right Errors pane to jump directly to the error location
            if is_click
                && mouse.column >= editor_right_edge
                && mouse.row >= goal_pane_h
                && mouse.row < main_h
            {
                if let Some(range) = app.error_char_ranges().first().cloned() {
                    let first_span = app.error_spans.first().cloned();
                    let buf = app.buffers.active_mut();
                    buf.selection_anchor = None;
                    buf.cursor_char = range.start.min(buf.rope.len_chars());
                    buf.sync_preferred_col();
                    if let Some(sp) = first_span {
                        app.status_msg = format!("Jumped to error at Ln {}, Col {}", sp.line, sp.col_start);
                    }
                    sync_goal_under_cursor(app, agda).await?;
                }
                return Ok(());
            }

            // 4. Click inside editor text viewport
            let gutter_offset = if app.keys.font_size <= 12.0 { 5 } else { 7 };
            if is_click && in_editor && mouse.row >= 2 && mouse.column >= gutter_offset {
                let buf = app.buffers.active_mut();
                let target_line = (buf.scroll_offset + (mouse.row - 2) as usize)
                    .min(buf.rope.len_lines().saturating_sub(1));
                let target_col = buf.h_scroll + (mouse.column - gutter_offset) as usize;
                let line_slice = buf.rope.line(target_line);
                let mut disp = 0usize;
                let mut char_col = 0usize;
                for ch in line_slice.chars() {
                    if ch == '\n' || ch == '\r' || disp >= target_col {
                        break;
                    }
                    disp += if ch == '\t' { 4 } else { 1 };
                    char_col += 1;
                }
                buf.selection_anchor = None;
                buf.cursor_char = buf.rope.line_to_char(target_line) + char_col;
                buf.sync_preferred_col();
                sync_goal_under_cursor(app, agda).await?;
            }
        }
        _ => {}
    }
    Ok(())
}

/// Processes one key event. Returns `Ok(true)` when the user requests quitting the application.
pub async fn handle_key_event(
    key: KeyEvent,
    app: &mut App,
    agda: &mut AgdaClient,
) -> Result<bool> {
    if app.show_help {
        if matches!(key.code, KeyCode::Esc | KeyCode::Enter | KeyCode::Char('q'))
            || app.keys.resolve(&key) == Some(EditorAction::Help)
        {
            app.show_help = false;
        }
        return Ok(false);
    }

    if app.show_about {
        if matches!(key.code, KeyCode::Esc | KeyCode::Enter | KeyCode::Char('q'))
            || app.keys.resolve(&key) == Some(EditorAction::About)
        {
            app.show_about = false;
        }
        return Ok(false);
    }

    if app.show_collab {
        if matches!(key.code, KeyCode::Esc | KeyCode::Enter | KeyCode::Char('q')) {
            app.show_collab = false;
        }
        return Ok(false);
    }

    if app.keys.resolve(&key) != Some(EditorAction::Quit) {
        app.quit_armed = false;
    }

    // 0. Search Library Lemmas Modal (`Alt+S`)
    if let Some(mut modal) = app.search_about.take() {
        if modal.unicode.is_active() {
            match key.code {
                KeyCode::Up => modal.unicode.select_prev(),
                KeyCode::Down => modal.unicode.select_next(),
                KeyCode::Tab | KeyCode::Enter => {
                    if let Some(sym) = modal.unicode.commit_selected() {
                        modal.query.push_str(&sym);
                    }
                }
                KeyCode::Esc => {
                    if let Some(raw) = modal.unicode.cancel() {
                        modal.query.push_str(&raw);
                    }
                }
                KeyCode::Backspace => modal.backspace(),
                KeyCode::Char(c) => modal.push_char(c),
                _ => {}
            }
            app.search_about = Some(modal);
            return Ok(false);
        }

        match key.code {
            KeyCode::Esc => {}
            KeyCode::Up => {
                modal.select_prev();
                app.search_about = Some(modal);
            }
            KeyCode::Down => {
                modal.select_next();
                app.search_about = Some(modal);
            }
            KeyCode::Tab => {
                if let Some(name) = modal.selected_name() {
                    app.buffers.active_mut().insert_text(name);
                }
            }
            KeyCode::Enter => {
                let q = modal.query.trim().to_string();
                if !q.is_empty() {
                    modal.searching = true;
                    app.search_about = Some(modal);
                    agda.search_about(&q).await?;
                }
            }
            KeyCode::Backspace => {
                modal.backspace();
                app.search_about = Some(modal);
            }
            KeyCode::Char(c) => {
                modal.push_char(c);
                app.search_about = Some(modal);
            }
            _ => app.search_about = Some(modal),
        }
        return Ok(false);
    }

    // 1. File Switcher Modal (`Ctrl+P`)
    if let Some(mut switcher) = app.switcher.take() {
        match key.code {
            KeyCode::Esc => {}
            KeyCode::Enter => {
                if let Some(target_path) = resolve_switcher_target(&switcher) {
                    if app.buffers.active().dirty {
                        app.buffers.active_mut().save()?;
                    }
                    match app.buffers.open_or_switch(target_path) {
                        Ok(opened) => switch_agda_target(agda, app, opened).await?,
                        Err(e) => app.scratch_display = format!("File open error:\n{}", e),
                    }
                }
            }
            KeyCode::Up => {
                switcher.select_prev();
                app.switcher = Some(switcher);
            }
            KeyCode::Down => {
                switcher.select_next();
                app.switcher = Some(switcher);
            }
            KeyCode::Backspace => {
                switcher.backspace();
                app.switcher = Some(switcher);
            }
            KeyCode::Char(c) => {
                switcher.push_char(c);
                app.switcher = Some(switcher);
            }
            _ => app.switcher = Some(switcher),
        }
        return Ok(false);
    }

    // 2. Outline Jumper Modal (`Ctrl+O`)
    if let Some(mut outline) = app.outline.take() {
        match key.code {
            KeyCode::Esc => {}
            KeyCode::Enter => {
                if let Some(item) = outline.selected().cloned() {
                    let buf = app.buffers.active_mut();
                    buf.selection_anchor = None;
                    buf.cursor_char = item.char_offset.min(buf.rope.len_chars());
                    buf.h_scroll = 0;
                    buf.sync_preferred_col();
                    app.status_msg = format!("Jumped to {} (Ln {})", item.name, item.line_idx + 1);
                }
                sync_goal_under_cursor(app, agda).await?;
            }
            KeyCode::Up => {
                outline.select_prev();
                app.outline = Some(outline);
            }
            KeyCode::Down => {
                outline.select_next();
                app.outline = Some(outline);
            }
            KeyCode::Backspace => {
                outline.backspace();
                app.outline = Some(outline);
            }
            KeyCode::Char(c) => {
                outline.push_char(c);
                app.outline = Some(outline);
            }
            _ => app.outline = Some(outline),
        }
        return Ok(false);
    }

    // 3. Bottom Command Prompt (`Ctrl+N` / `Ctrl+D`)
    if let Some(mut prompt) = app.prompt.take() {
        if prompt.unicode.is_active() {
            match key.code {
                KeyCode::Up => prompt.unicode.select_prev(),
                KeyCode::Down => prompt.unicode.select_next(),
                KeyCode::Tab | KeyCode::Enter => {
                    if let Some(sym) = prompt.unicode.commit_selected() {
                        prompt.input.push_str(&sym);
                    }
                }
                KeyCode::Esc => {
                    if let Some(raw) = prompt.unicode.cancel() {
                        prompt.input.push_str(&raw);
                    }
                }
                KeyCode::Backspace => prompt.backspace(),
                KeyCode::Char(c) => prompt.push_char(c),
                _ => {}
            }
            app.prompt = Some(prompt);
            return Ok(false);
        }

        match key.code {
            KeyCode::Esc => {}
            KeyCode::Enter => {
                let expr = prompt.input.trim().to_string();
                let active_goal = app.buffers.active().goals.active_goal_id;
                if !expr.is_empty() {
                    match prompt.kind {
                        PromptKind::Normalize => agda.normalize(&expr, active_goal).await?,
                        PromptKind::InferType => agda.infer_type(&expr, active_goal).await?,
                    }
                }
            }
            KeyCode::Backspace => {
                prompt.backspace();
                app.prompt = Some(prompt);
            }
            KeyCode::Char(c) => {
                prompt.push_char(c);
                app.prompt = Some(prompt);
            }
            _ => app.prompt = Some(prompt),
        }
        return Ok(false);
    }

    // 4. Floating `\` Unicode Popup in Editor
    if app.unicode.is_active() {
        match key.code {
            KeyCode::Up => app.unicode.select_prev(),
            KeyCode::Down => app.unicode.select_next(),
            KeyCode::Tab | KeyCode::Enter => {
                if let Some(sym) = app.unicode.commit_selected() {
                    app.buffers.active_mut().insert_text(&sym);
                }
            }
            KeyCode::Esc => {
                if let Some(raw) = app.unicode.cancel() {
                    app.buffers.active_mut().insert_text(&raw);
                }
            }
            KeyCode::Backspace => {
                if !app.unicode.backspace() {
                    app.buffers.active_mut().delete_backward();
                }
            }
            KeyCode::Char(c) => {
                if let Some(text) = app.unicode.push(c) {
                    app.buffers.active_mut().insert_text(&text);
                }
            }
            _ => {}
        }
        sync_goal_under_cursor(app, agda).await?;
        return Ok(false);
    }

    // 4b. Pen Scratchpad stroke undo/redo & expression commit when open
    if app.sketchpad.open {
        if key.modifiers == KeyModifiers::CONTROL && key.code == KeyCode::Char('z') {
            app.sketchpad.undo_stroke();
            return Ok(false);
        }
        if key.modifiers == KeyModifiers::CONTROL && key.code == KeyCode::Char('y') {
            app.sketchpad.redo_stroke();
            return Ok(false);
        }
        if !app.sketchpad.tokens.is_empty()
            && key.modifiers == KeyModifiers::NONE
            && key.code == KeyCode::Enter
        {
            if let Some(expr) = app.sketchpad.commit_all_tokens() {
                app.buffers.active_mut().insert_text(&expr);
                sync_goal_under_cursor(app, agda).await?;
                return Ok(false);
            }
        }
    }

    // 5. Configured TOML Keybindings
    if let Some(action) = app.keys.resolve(&key) {
        if execute_action(action, app, agda).await? {
            return Ok(true);
        }
    } else {
        // 6. Standard Navigation, Word Jump, Selection & Character Input
        let shift = key.modifiers.contains(KeyModifiers::SHIFT);
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let buf = app.buffers.active_mut();
        match key.code {
            KeyCode::Left if ctrl => buf.move_word_left(shift),
            KeyCode::Right if ctrl => buf.move_word_right(shift),
            KeyCode::Backspace if ctrl => buf.delete_word_backward(),
            KeyCode::Home => buf.move_cursor(0, 0, true, false, shift),
            KeyCode::End => buf.move_cursor(0, 0, false, true, shift),
            KeyCode::Left => buf.move_cursor(0, -1, false, false, shift),
            KeyCode::Right => buf.move_cursor(0, 1, false, false, shift),
            KeyCode::Up => buf.move_cursor(-1, 0, false, false, shift),
            KeyCode::Down => buf.move_cursor(1, 0, false, false, shift),
            KeyCode::PageUp => buf.move_cursor(-15, 0, false, false, shift),
            KeyCode::PageDown => buf.move_cursor(15, 0, false, false, shift),
            KeyCode::Enter => app.insert_newline_with_indent(),
            KeyCode::Backspace => buf.delete_backward(),
            KeyCode::Delete => buf.delete_forward(),
            KeyCode::Char(c)
                if !key.modifiers.contains(KeyModifiers::CONTROL)
                    && !key.modifiers.contains(KeyModifiers::ALT) =>
            {
                if let Some(text) = app.unicode.push(c) {
                    app.buffers.active_mut().insert_text(&text);
                }
            }
            _ => {}
        }
    }

    sync_goal_under_cursor(app, agda).await?;
    Ok(false)
}

async fn sync_goal_under_cursor(app: &mut App, agda: &mut AgdaClient) -> Result<()> {
    let (entered_goal, no_active_goal) = {
        let buf = app.buffers.active_mut();
        (
            buf.goals.update_cursor(buf.cursor_char),
            buf.goals.active_goal_id.is_none(),
        )
    };
    if let Some(goal_id) = entered_goal {
        agda.goal_type_and_context(goal_id).await?;
    } else if no_active_goal && !app.all_goals_summary.is_empty() {
        app.goal_display = app.all_goals_summary.clone();
    }
    Ok(())
}

async fn execute_action(
    action: EditorAction,
    app: &mut App,
    agda: &mut AgdaClient,
) -> Result<bool> {
    if let Some(effect) = app.perform_action(action)? {
        match effect {
            AppEffect::Quit => return Ok(true),
            AppEffect::Load => agda.load().await?,
            AppEffect::Abort => agda.abort().await?,
            AppEffect::SwitchFile(path) => switch_agda_target(agda, app, path).await?,
            AppEffect::WhyInScope { name, goal_id } => agda.why_in_scope(&name, goal_id).await?,
            AppEffect::HelperFunction { goal_id, expr } => {
                agda.helper_function(goal_id, &expr).await?;
            }
            AppEffect::AutoProof { goal_id, hints } => agda.auto_one(goal_id, &hints).await?,
            AppEffect::Refine { goal_id, expr } => agda.refine(goal_id, &expr).await?,
            AppEffect::CaseSplit { goal_id, var } => agda.case_split(goal_id, &var).await?,
        }
    }
    Ok(false)
}
