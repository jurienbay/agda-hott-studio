#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpanRange {
    pub start: usize,
    pub end: usize,
}

impl SpanRange {
    pub fn new(start: usize, end: usize) -> Self {
        Self { start, end }
    }

    pub fn contains_inclusive(&self, pos: usize) -> bool {
        pos >= self.start && pos <= self.end
    }

    pub fn contains_exclusive(&self, pos: usize) -> bool {
        pos >= self.start && pos < self.end
    }

    pub fn is_empty(&self) -> bool {
        self.start >= self.end
    }

    pub fn shift_insert(&mut self, pos: usize, len: usize) {
        if len == 0 {
            return;
        }
        if pos <= self.start {
            self.start += len;
            self.end += len;
        } else if pos < self.end {
            self.end += len;
        }
    }

    pub fn shift_remove(&mut self, start: usize, len: usize) {
        if len == 0 {
            return;
        }
        let end = start + len;
        if end <= self.start {
            self.start -= len;
            self.end -= len;
        } else if start < self.end {
            let removed_before = self.start.saturating_sub(start);
            let removed_inside = end.min(self.end).saturating_sub(start.max(self.start));
            self.start -= removed_before;
            self.end = self.end.saturating_sub(removed_before + removed_inside);
        }
    }
}
