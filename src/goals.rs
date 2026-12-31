use crate::span::SpanRange;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoalSpan {
    pub id: usize,
    pub range: SpanRange,
}

impl GoalSpan {
    pub fn new(id: usize, start_char: usize, end_char: usize) -> Self {
        Self {
            id,
            range: SpanRange::new(start_char, end_char),
        }
    }

    pub fn inner_text(&self, rope: &ropey::Rope) -> String {
        let total = rope.len_chars();
        let inner_start = (self.range.start + 2).min(total);
        let inner_end = self.range.end.saturating_sub(2).max(inner_start).min(total);
        rope.slice(inner_start..inner_end)
            .to_string()
            .trim()
            .to_string()
    }
}

#[derive(Default)]
pub struct GoalTracker {
    pub goals: Vec<GoalSpan>,
    pub active_goal_id: Option<usize>,
}

impl GoalTracker {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_goals(&mut self, mut goals: Vec<GoalSpan>) {
        goals.sort_by_key(|g| g.range.start);
        self.goals = goals;
        self.active_goal_id = None;
    }

    pub fn goal_at(&self, cursor_char: usize) -> Option<&GoalSpan> {
        self.goals
            .iter()
            .find(|g| g.range.contains_inclusive(cursor_char))
    }

    pub fn update_cursor(&mut self, cursor_char: usize) -> Option<usize> {
        let current = self.goal_at(cursor_char).map(|g| g.id);
        if current != self.active_goal_id {
            self.active_goal_id = current;
            return current;
        }
        None
    }

    pub fn next_goal_cursor(&self, cursor_char: usize) -> Option<usize> {
        let target = match self
            .goals
            .iter()
            .find(|g| g.range.start > cursor_char) {
                Some(i) => i,
                _ => match self.goals.first() {
                    Some(j) => j,
                    _ => return None
                }
            };
        Some((target.range.start + 2).min(target.range.end))
    }

    pub fn on_insert(&mut self, pos: usize, len: usize) {
        self.goals
            .iter_mut()
            .for_each(|g| g.range.shift_insert(pos, len));
    }

    pub fn on_remove(&mut self, start: usize, len: usize) {
        self.goals
            .iter_mut()
            .for_each(|g| g.range.shift_remove(start, len));
    }
}
