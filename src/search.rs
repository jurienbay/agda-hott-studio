use crate::unicode::UnicodeInput;

#[derive(Debug, Clone)]
pub struct SearchLemmaItem {
    pub name: String,
    pub signature: String,
}

pub struct SearchAboutState {
    pub query: String,
    pub unicode: UnicodeInput,
    pub items: Vec<SearchLemmaItem>,
    pub selected: usize,
    pub raw_output: String,
    pub searching: bool,
}

impl SearchAboutState {
    pub fn new(initial_query: String) -> Self {
        Self {
            query: initial_query,
            unicode: UnicodeInput::new(),
            items: Vec::new(),
            selected: 0,
            raw_output: "Type identifiers or type terms (supports \\ Unicode) and press Enter."
                .into(),
            searching: false,
        }
    }

    pub fn push_char(&mut self, c: char) {
        if let Some(resolved) = self.unicode.push(c) {
            self.query.push_str(&resolved);
        }
    }

    pub fn backspace(&mut self) {
        if !self.unicode.backspace() {
            self.query.pop();
        }
    }

    pub fn select_prev(&mut self) {
        if !self.items.is_empty() {
            self.selected = self.selected.saturating_sub(1);
        }
    }

    pub fn select_next(&mut self) {
        if self.selected + 1 < self.items.len() {
            self.selected += 1;
        }
    }

    pub fn selected_name(&self) -> Option<&str> {
        self.items.get(self.selected).map(|i| i.name.as_str())
    }

    pub fn set_results(&mut self, text: String) {
        self.searching = false;
        self.selected = 0;
        self.items = text
            .lines()
            .filter_map(|line| {
                let (name, sig) = line.trim().split_once(" : ")?;
                let clean_name = name.trim();
                (!clean_name.is_empty() && !clean_name.contains(' ')).then(|| SearchLemmaItem {
                    name: clean_name.to_string(),
                    signature: sig.trim().to_string(),
                })
            })
            .collect();
        self.raw_output = text;
    }
}
