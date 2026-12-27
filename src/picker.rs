use nucleo_matcher::{
    pattern::{AtomKind, CaseMatching, Normalization, Pattern},
    Config, Matcher, Utf32Str,
};
use ratatui::widgets::ListState;

pub struct Picker<T> {
    pub items: Vec<T>,
    pub query: String,
    pub state: ListState,
    text_fn: fn(&T) -> String,
}

impl<T> Picker<T> {
    pub fn new(items: Vec<T>, text_fn: fn(&T) -> String) -> Self {
        let mut state = ListState::default();
        if !items.is_empty() {
            state.select(Some(0));
        }
        Self {
            items,
            query: String::new(),
            state,
            text_fn,
        }
    }

    pub fn filtered(&self) -> Vec<&T> {
        if self.query.is_empty() {
            return self.items.iter().collect();
        }
        let mut matcher = Matcher::new(Config::DEFAULT);
        let pat = Pattern::new(
            &self.query,
            CaseMatching::Ignore,
            Normalization::Smart,
            AtomKind::Fuzzy,
        );
        let mut buf = Vec::new();
        let mut scored: Vec<(u32, &T)> = self
            .items
            .iter()
            .filter_map(|item| {
                let haystack = (self.text_fn)(item);
                pat.score(Utf32Str::new(&haystack, &mut buf), &mut matcher)
                    .map(|score| (score, item))
            })
            .collect();
        scored.sort_by_key(|a| std::cmp::Reverse(a.0));
        scored.into_iter().map(|(_, item)| item).collect()
    }

    pub fn push_char(&mut self, c: char) {
        self.query.push(c);
        self.reset_selection();
    }

    pub fn backspace(&mut self) {
        self.query.pop();
        self.reset_selection();
    }

    fn reset_selection(&mut self) {
        let has_items = !self.filtered().is_empty();
        self.state.select(has_items.then_some(0));
    }

    pub fn select_next(&mut self) {
        let len = self.filtered().len();
        if len > 0 {
            let next = self.state.selected().map_or(0, |i| (i + 1) % len);
            self.state.select(Some(next));
        }
    }

    pub fn select_prev(&mut self) {
        let len = self.filtered().len();
        if len > 0 {
            let prev = match self.state.selected() {
                Some(0) | None => len - 1,
                Some(i) => i - 1,
            };
            self.state.select(Some(prev));
        }
    }

    pub fn selected(&self) -> Option<&T> {
        let matches = self.filtered();
        let idx = self.state.selected().unwrap_or(0);
        matches.get(idx).or_else(|| matches.first()).copied()
    }
}
