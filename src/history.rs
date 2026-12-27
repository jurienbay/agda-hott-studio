use ropey::Rope;

#[derive(Clone)]
pub struct EditorSnapshot {
    pub rope: Rope,
    pub cursor_char: usize,
}

pub struct History {
    undo_stack: Vec<EditorSnapshot>,
    redo_stack: Vec<EditorSnapshot>,
    max_entries: usize,
}

impl History {
    pub fn new() -> Self {
        Self {
            undo_stack: Vec::with_capacity(128),
            redo_stack: Vec::with_capacity(64),
            max_entries: 200,
        }
    }

    pub fn record(&mut self, rope: &Rope, cursor_char: usize) {
        if let Some(last) = self.undo_stack.last() {
            if last.rope == *rope {
                return;
            }
        }
        if self.undo_stack.len() >= self.max_entries {
            self.undo_stack.remove(0);
        }
        self.undo_stack.push(EditorSnapshot {
            rope: rope.clone(),
            cursor_char,
        });
        self.redo_stack.clear();
    }

    pub fn undo(&mut self, current_rope: &Rope, current_cursor: usize) -> Option<EditorSnapshot> {
        let prev = self.undo_stack.pop()?;
        self.redo_stack.push(EditorSnapshot {
            rope: current_rope.clone(),
            cursor_char: current_cursor,
        });
        Some(prev)
    }

    pub fn redo(&mut self, current_rope: &Rope, current_cursor: usize) -> Option<EditorSnapshot> {
        let next = self.redo_stack.pop()?;
        self.undo_stack.push(EditorSnapshot {
            rope: current_rope.clone(),
            cursor_char: current_cursor,
        });
        Some(next)
    }
}
