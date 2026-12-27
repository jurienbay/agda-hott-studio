use crate::agda::GiveResult;
use crate::goals::GoalTracker;
use crate::highlight::Highlighter;
use crate::history::History;
use anyhow::Result;
use ropey::Rope;
use std::fs;
use std::path::{Path, PathBuf};

pub struct BufferState {
    pub file_path: PathBuf,
    pub rope: Rope,
    pub history: History,
    pub cursor_char: usize,
    pub preferred_col: usize,
    pub scroll_offset: usize,
    pub h_scroll: usize,
    pub goals: GoalTracker,
    pub highlighter: Highlighter,
    pub dirty: bool,
    pub selection_anchor: Option<usize>,
}

impl BufferState {
    pub fn open(file_path: PathBuf) -> Result<Self> {
        if !file_path.exists() {
            if let Some(parent) = file_path.parent() {
                if !parent.as_os_str().is_empty() {
                    fs::create_dir_all(parent)?;
                }
            }
            let mod_name = module_name_from_path(&file_path);
            let template = format!(
                "{{-# OPTIONS --cubical --guardedness #-}}\nmodule {} where\n\nopen import Cubical.Foundations.Prelude\n",
                mod_name
            );
            fs::write(&file_path, template)?;
        }

        let text = fs::read_to_string(&file_path)?;
        Ok(Self {
            file_path,
            rope: Rope::from_str(&text),
            history: History::new(),
            cursor_char: 0,
            preferred_col: 0,
            scroll_offset: 0,
            h_scroll: 0,
            goals: GoalTracker::new(),
            highlighter: Highlighter::new(),
            dirty: false,
            selection_anchor: None,
        })
    }

    pub fn display_name(&self) -> String {
        self.file_path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| self.file_path.to_string_lossy().into_owned())
    }

    pub fn save(&mut self) -> Result<()> {
        fs::write(&self.file_path, self.rope.to_string())?;
        self.dirty = false;
        Ok(())
    }

    pub fn cursor_line_col(&self) -> (usize, usize) {
        let line = self.rope.char_to_line(self.cursor_char);
        (line, self.cursor_char - self.rope.line_to_char(line))
    }

    pub fn sync_preferred_col(&mut self) {
        self.preferred_col = self.cursor_line_col().1;
    }

    fn line_len_clean(&self, line_idx: usize) -> usize {
        let line = self.rope.line(line_idx);
        let mut len = line.len_chars();
        if len > 0 && line.char(len - 1) == '\n' {
            len -= 1;
            if len > 0 && line.char(len - 1) == '\r' {
                len -= 1;
            }
        }
        len
    }

    pub fn selection_range(&self) -> Option<(usize, usize)> {
        let anchor = self.selection_anchor?;
        (anchor != self.cursor_char)
            .then(|| (anchor.min(self.cursor_char), anchor.max(self.cursor_char)))
    }

    pub fn selected_text(&self) -> Option<String> {
        let (s, e) = self.selection_range()?;
        Some(self.rope.slice(s..e).to_string())
    }

    /// Core primitive: replaces `[start..end)` with `replacement` while keeping goals & highlights synced.
    pub fn replace_range(&mut self, start: usize, end: usize, replacement: &str) {
        let old_len = end.saturating_sub(start);
        if old_len > 0 {
            self.rope.remove(start..end);
            self.goals.on_remove(start, old_len);
            self.highlighter.on_remove(start, old_len);
        }
        let new_len = replacement.chars().count();
        if new_len > 0 {
            self.rope.insert(start, replacement);
            self.goals.on_insert(start, new_len);
            self.highlighter.on_insert(start, new_len);
        }
        self.dirty = true;
    }

    pub fn insert_text(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }
        self.history.record(&self.rope, self.cursor_char);
        let (start, end) = self.selection_range().unwrap_or((self.cursor_char, self.cursor_char));
        self.selection_anchor = None;
        self.replace_range(start, end, text);
        self.cursor_char = start + text.chars().count();
        self.sync_preferred_col();
    }

    pub fn delete_backward(&mut self) {
        if let Some((s, e)) = self.selection_range() {
            self.history.record(&self.rope, self.cursor_char);
            self.selection_anchor = None;
            self.replace_range(s, e, "");
            self.cursor_char = s;
            self.sync_preferred_col();
        } else if self.cursor_char > 0 {
            self.history.record(&self.rope, self.cursor_char);
            self.selection_anchor = None;
            let pos = self.cursor_char - 1;
            self.replace_range(pos, self.cursor_char, "");
            self.cursor_char = pos;
            self.sync_preferred_col();
        }
    }

    pub fn delete_forward(&mut self) {
        if let Some((s, e)) = self.selection_range() {
            self.history.record(&self.rope, self.cursor_char);
            self.selection_anchor = None;
            self.replace_range(s, e, "");
            self.cursor_char = s;
            self.sync_preferred_col();
        } else if self.cursor_char < self.rope.len_chars() {
            self.history.record(&self.rope, self.cursor_char);
            self.selection_anchor = None;
            self.replace_range(self.cursor_char, self.cursor_char + 1, "");
            self.sync_preferred_col();
        }
    }

    pub fn delete_line(&mut self) {
        let (line_idx, _) = self.cursor_line_col();
        let line_start = self.rope.line_to_char(line_idx);
        let line_end = if line_idx + 1 < self.rope.len_lines() {
            self.rope.line_to_char(line_idx + 1)
        } else {
            self.rope.len_chars()
        };
        if line_end > line_start {
            self.history.record(&self.rope, self.cursor_char);
            self.selection_anchor = None;
            self.replace_range(line_start, line_end, "");
            self.cursor_char = line_start.min(self.rope.len_chars());
            self.sync_preferred_col();
        }
    }

    pub fn move_cursor(&mut self, d_line: isize, d_col: isize, home: bool, end: bool, extend: bool) {
        if extend {
            if self.selection_anchor.is_none() {
                self.selection_anchor = Some(self.cursor_char);
            }
        } else {
            self.selection_anchor = None;
        }

        if home {
            let line = self.cursor_line_col().0;
            self.cursor_char = self.rope.line_to_char(line);
            self.sync_preferred_col();
            return;
        }
        if end {
            let line = self.cursor_line_col().0;
            self.cursor_char = self.rope.line_to_char(line) + self.line_len_clean(line);
            self.sync_preferred_col();
            return;
        }
        if d_col < 0 {
            self.cursor_char = self.cursor_char.saturating_sub(d_col.unsigned_abs());
            self.sync_preferred_col();
        } else if d_col > 0 {
            self.cursor_char = (self.cursor_char + d_col as usize).min(self.rope.len_chars());
            self.sync_preferred_col();
        }
        if d_line != 0 {
            let (line, _) = self.cursor_line_col();
            let target = (line as isize + d_line)
                .clamp(0, self.rope.len_lines().saturating_sub(1) as isize)
                as usize;
            let col = self.preferred_col.min(self.line_len_clean(target));
            self.cursor_char = self.rope.line_to_char(target) + col;
        }
    }

    fn is_agda_ident_char(c: char) -> bool {
        !c.is_whitespace()
            && !matches!(
                c,
                '(' | ')' | '{' | '}' | '[' | ']' | ';' | ':' | '"' | '@' | '`' | ',' | '|'
            )
    }

    /// Extracts the Agda identifier under or immediately adjacent to the cursor.
    pub fn identifier_at_cursor(&self) -> Option<String> {
        let idx = self.cursor_char.min(self.rope.len_chars());

        let before_rev: Vec<char> = self
            .rope
            .chars_at(idx)
            .reversed()
            .take_while(|&c| Self::is_agda_ident_char(c))
            .collect();

        let after: String = self
            .rope
            .chars_at(idx)
            .take_while(|&c| Self::is_agda_ident_char(c))
            .collect();

        if before_rev.is_empty() && after.is_empty() {
            return None;
        }

        let mut ident: String = before_rev.into_iter().rev().collect();
        ident.push_str(&after);
        Some(ident)
    }

    /// Returns the character offset of the previous word boundary before `pos`.
    fn prev_word_boundary(&self, pos: usize) -> usize {
        let mut iter = self.rope.chars_at(pos).reversed().peekable();
        let mut step = 0usize;

        while iter.next_if(|c| c.is_whitespace()).is_some() {
            step += 1;
        }
        while iter.next_if(|&c| Self::is_agda_ident_char(c)).is_some() {
            step += 1;
        }
        if step == 0 && iter.next().is_some() {
            step = 1;
        }

        pos.saturating_sub(step)
    }

    /// Returns the character offset of the next word boundary after `pos`.
    fn next_word_boundary(&self, pos: usize) -> usize {
        let mut iter = self.rope.chars_at(pos).peekable();
        let mut step = 0usize;

        while iter.next_if(|&c| Self::is_agda_ident_char(c)).is_some() {
            step += 1;
        }
        while iter.next_if(|c| c.is_whitespace()).is_some() {
            step += 1;
        }
        if step == 0 && iter.next().is_some() {
            step = 1;
        }

        (pos + step).min(self.rope.len_chars())
    }

    pub fn move_word_left(&mut self, extend: bool) {
        self.selection_anchor = extend.then(|| self.selection_anchor.unwrap_or(self.cursor_char));
        self.cursor_char = self.prev_word_boundary(self.cursor_char);
        self.sync_preferred_col();
    }

    pub fn move_word_right(&mut self, extend: bool) {
        self.selection_anchor = extend.then(|| self.selection_anchor.unwrap_or(self.cursor_char));
        self.cursor_char = self.next_word_boundary(self.cursor_char);
        self.sync_preferred_col();
    }

    pub fn delete_word_backward(&mut self) {
        if self.selection_range().is_some() {
            self.delete_backward();
            return;
        }
        let end = self.cursor_char;
        let start = self.prev_word_boundary(end);
        if start < end {
            self.history.record(&self.rope, self.cursor_char);
            self.replace_range(start, end, "");
            self.cursor_char = start;
            self.sync_preferred_col();
        }
    }

    pub fn toggle_comment(&mut self) {
        let (start_char, end_char) = self
            .selection_range()
            .unwrap_or((self.cursor_char, self.cursor_char));
        let first_line = self.rope.char_to_line(start_char);
        let mut last_line = self.rope.char_to_line(end_char);
        if end_char > start_char
            && end_char == self.rope.line_to_char(last_line)
            && last_line > first_line
        {
            last_line -= 1;
        }

        let mut all_commented = true;
        for line_idx in first_line..=last_line {
            let line_str = self.rope.line(line_idx).to_string();
            let trimmed = line_str.trim_start();
            if !trimmed.is_empty() && !trimmed.starts_with("--") {
                all_commented = false;
                break;
            }
        }

        self.history.record(&self.rope, self.cursor_char);
        self.selection_anchor = None;

        for line_idx in (first_line..=last_line).rev() {
            let line_str = self.rope.line(line_idx).to_string();
            let clean = line_str.trim_end_matches(&['\r', '\n'][..]);
            if clean.trim().is_empty() {
                continue;
            }
            let line_start = self.rope.line_to_char(line_idx);
            let indent_chars = clean.chars().take_while(|c| c.is_whitespace()).count();
            let pos = line_start + indent_chars;

            if all_commented {
                let rest: String = clean.chars().skip(indent_chars).collect();
                let remove_len = if rest.starts_with("-- ") {
                    3
                } else if rest.starts_with("--") {
                    2
                } else {
                    0
                };
                if remove_len > 0 {
                    self.replace_range(pos, pos + remove_len, "");
                }
            } else {
                self.replace_range(pos, pos, "-- ");
            }
        }
        self.cursor_char = self.cursor_char.min(self.rope.len_chars());
        self.sync_preferred_col();
    }

    fn clamp_cursor_into_viewport(&mut self, visible_height: usize) {
        let total = self.rope.len_lines();
        if total == 0 || visible_height == 0 {
            return;
        }
        let (cur_line, _) = self.cursor_line_col();
        let top_bound = self.scroll_offset;
        let bottom_bound = (self.scroll_offset + visible_height.saturating_sub(1)).min(total - 1);

        if cur_line < top_bound {
            let col = self.preferred_col.min(self.line_len_clean(top_bound));
            self.cursor_char = self.rope.line_to_char(top_bound) + col;
        } else if cur_line > bottom_bound {
            let col = self.preferred_col.min(self.line_len_clean(bottom_bound));
            self.cursor_char = self.rope.line_to_char(bottom_bound) + col;
        }
    }

    /// Scrolls `scroll_offset` directly by `delta_lines` (mouse wheel) without fighting `ensure_cursor_visible`.
    pub fn scroll_viewport(&mut self, delta_lines: isize, visible_height: usize) {
        let total = self.rope.len_lines();
        if total == 0 || visible_height == 0 {
            return;
        }
        let max_scroll = total.saturating_sub(visible_height);
        self.scroll_offset = (self.scroll_offset as isize + delta_lines)
            .clamp(0, max_scroll as isize) as usize;
        self.clamp_cursor_into_viewport(visible_height);
    }

    /// Sets `scroll_offset` directly to `target_offset` (scrollbar track click/drag).
    pub fn set_scroll_offset(&mut self, target_offset: usize, visible_height: usize) {
        let total = self.rope.len_lines();
        if total == 0 || visible_height == 0 {
            return;
        }
        let max_scroll = total.saturating_sub(visible_height);
        self.scroll_offset = target_offset.min(max_scroll);
        self.clamp_cursor_into_viewport(visible_height);
    }

    pub fn apply_give(&mut self, goal_id: usize, result: GiveResult) -> bool {
        let Some(idx) = self.goals.goals.iter().position(|g| g.id == goal_id) else {
            return false;
        };
        let goal = self.goals.goals[idx].clone();
        if goal.range.end > self.rope.len_chars() {
            return false;
        }

        self.history.record(&self.rope, self.cursor_char);
        self.selection_anchor = None;

        let replacement = match result {
            GiveResult::Text(s) => s,
            GiveResult::Keep => goal.inner_text(&self.rope),
            GiveResult::Paren => format!("({})", goal.inner_text(&self.rope)),
        };
        let new_len = replacement.chars().count();
        self.replace_range(goal.range.start, goal.range.end, &replacement);
        self.goals.goals.remove(idx);
        self.goals.active_goal_id = None;
        self.cursor_char = (goal.range.start + new_len).min(self.rope.len_chars());
        self.sync_preferred_col();
        true
    }

    pub fn apply_make_case(&mut self, clauses: Vec<String>) -> bool {
        if clauses.is_empty() {
            return false;
        }
        let (line_idx, _) = self.cursor_line_col();
        let line_start = self.rope.line_to_char(line_idx);
        let line_end = line_start + self.line_len_clean(line_idx);

        self.history.record(&self.rope, self.cursor_char);
        self.selection_anchor = None;
        self.replace_range(line_start, line_end, &clauses.join("\n"));
        self.cursor_char = line_start.min(self.rope.len_chars());
        self.sync_preferred_col();
        true
    }

    pub fn undo(&mut self) -> bool {
        let Some(snap) = self.history.undo(&self.rope, self.cursor_char) else {
            return false;
        };
        self.rope = snap.rope;
        self.cursor_char = snap.cursor_char.min(self.rope.len_chars());
        self.selection_anchor = None;
        self.dirty = true;
        self.sync_preferred_col();
        true
    }

    pub fn redo(&mut self) -> bool {
        let Some(snap) = self.history.redo(&self.rope, self.cursor_char) else {
            return false;
        };
        self.rope = snap.rope;
        self.cursor_char = snap.cursor_char.min(self.rope.len_chars());
        self.selection_anchor = None;
        self.dirty = true;
        self.sync_preferred_col();
        true
    }

    pub fn ensure_cursor_visible(&mut self, visible_height: usize, visible_width: usize) {
        let (cursor_line, cursor_col) = self.cursor_line_col();
        if visible_height > 0 {
            let v_margin = 2.min(visible_height / 2);
            if cursor_line < self.scroll_offset + v_margin {
                self.scroll_offset = cursor_line.saturating_sub(v_margin);
            } else if cursor_line + v_margin >= self.scroll_offset + visible_height {
                self.scroll_offset = (cursor_line + v_margin + 1).saturating_sub(visible_height);
            }
        }
        if visible_width > 0 {
            let display_col: usize = self
                .rope
                .line(cursor_line)
                .chars()
                .take(cursor_col)
                .map(|c| if c == '\t' { 4 } else { 1 })
                .sum();
            let h_margin = 4.min(visible_width / 3);
            if display_col < self.h_scroll + h_margin {
                self.h_scroll = display_col.saturating_sub(h_margin);
            } else if display_col + h_margin >= self.h_scroll + visible_width {
                self.h_scroll = (display_col + h_margin + 1).saturating_sub(visible_width);
            }
        }
    }
}

/// Zipper-backed buffer manager guaranteeing an active buffer without raw index lookups.
pub struct BufferManager {
    left: Vec<BufferState>,
    active: BufferState,
    right: Vec<BufferState>,
    next_id: usize,
    active_id: usize,
}

impl BufferManager {
    pub fn new(initial: BufferState) -> Self {
        Self {
            left: Vec::new(),
            active: initial,
            right: Vec::new(),
            next_id: 1,
            active_id: 0,
        }
    }

    pub fn active(&self) -> &BufferState {
        &self.active
    }

    pub fn active_mut(&mut self) -> &mut BufferState {
        &mut self.active
    }

    pub fn active_id(&self) -> usize {
        self.active_id
    }

    pub fn iter_tabs(&self) -> impl Iterator<Item = (&BufferState, bool)> {
        self.left
            .iter()
            .map(|b| (b, false))
            .chain(std::iter::once((&self.active, true)))
            .chain(self.right.iter().map(|b| (b, false)))
    }

    pub fn len(&self) -> usize {
        self.left.len() + 1 + self.right.len()
    }

    pub fn open_or_switch(&mut self, path: PathBuf) -> Result<PathBuf> {
        let target_canon = fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
        let matches = |b: &BufferState| {
            fs::canonicalize(&b.file_path).unwrap_or_else(|_| b.file_path.clone()) == target_canon
        };

        if matches(&self.active) {
            return Ok(self.active.file_path.clone());
        }

        if let Some(pos) = self.left.iter().position(matches) {
            let mut tail = self.left.split_off(pos);
            let chosen = tail.remove(0);
            let old_active = std::mem::replace(&mut self.active, chosen);
            tail.push(old_active);
            tail.append(&mut self.right);
            self.right = tail;
            self.bump_id();
            return Ok(self.active.file_path.clone());
        }

        if let Some(pos) = self.right.iter().position(matches) {
            let mut rest = self.right.split_off(pos);
            let chosen = rest.remove(0);
            let old_active = std::mem::replace(&mut self.active, chosen);
            self.left.push(old_active);
            self.left.append(&mut self.right);
            self.right = rest;
            self.bump_id();
            return Ok(self.active.file_path.clone());
        }

        let buf = BufferState::open(path)?;
        let old_active = std::mem::replace(&mut self.active, buf);
        self.left.push(old_active);
        self.left.append(&mut self.right);
        self.bump_id();
        Ok(self.active.file_path.clone())
    }

    pub fn close_active(&mut self) -> Result<Option<PathBuf>> {
        if self.len() <= 1 {
            return Ok(None);
        }
        if self.active.dirty {
            self.active.save()?;
        }
        let replacement = if !self.right.is_empty() {
            self.right.remove(0)
        } else {
            self.left.pop().expect("len > 1 guarantees a left buffer")
        };
        self.active = replacement;
        self.bump_id();
        Ok(Some(self.active.file_path.clone()))
    }

    pub fn cycle(&mut self, delta: isize) -> Option<PathBuf> {
        let len = self.len();
        if len <= 1 {
            return None;
        }
        let target_idx = ((self.left.len() as isize + delta).rem_euclid(len as isize)) as usize;
        let mut all = Vec::with_capacity(len);
        all.append(&mut self.left);
        let placeholder = BufferState {
            file_path: PathBuf::new(),
            rope: Rope::new(),
            history: History::new(),
            cursor_char: 0,
            preferred_col: 0,
            scroll_offset: 0,
            h_scroll: 0,
            goals: GoalTracker::new(),
            highlighter: Highlighter::new(),
            dirty: false,
            selection_anchor: None,
        };
        all.push(std::mem::replace(&mut self.active, placeholder));
        all.append(&mut self.right);

        let mut tail = all.split_off(target_idx);
        self.active = tail.remove(0);
        self.left = all;
        self.right = tail;
        self.bump_id();
        Some(self.active.file_path.clone())
    }

    fn bump_id(&mut self) {
        self.active_id = self.next_id;
        self.next_id += 1;
    }
}

fn module_name_from_path(path: &Path) -> String {
    let parts: Vec<String> = path
        .with_extension("")
        .components()
        .filter_map(|c| match c {
            std::path::Component::Normal(s) => Some(s.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect();
    if parts.is_empty() {
        "Sandbox".into()
    } else {
        parts.join(".")
    }
}

pub fn discover_agda_files(root: &Path) -> Vec<PathBuf> {
    let mut results = Vec::new();
    collect_agda_recursive(root, &mut results, 0);
    results.sort();
    results
}

fn collect_agda_recursive(dir: &Path, out: &mut Vec<PathBuf>, depth: usize) {
    if depth > 5 {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        if name_str.starts_with('.') || name_str == "target" || name_str == "_build" {
            continue;
        }
        if path.is_dir() {
            collect_agda_recursive(&path, out, depth + 1);
        } else if path.extension().and_then(|e| e.to_str()) == Some("agda") {
            out.push(path.strip_prefix(".").unwrap_or(&path).to_path_buf());
        }
    }
}
