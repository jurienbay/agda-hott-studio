use crate::span::SpanRange;
use ratatui::style::{Color, Modifier, Style};
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct DefinitionSite {
    pub filepath: PathBuf,
    pub char_offset: usize,
}

#[derive(Debug, Clone)]
pub struct HighlightSpan {
    pub range: SpanRange,
    pub style: Style,
    pub definition_site: Option<DefinitionSite>,
}

#[derive(Default)]
pub struct Highlighter {
    pub spans: Vec<HighlightSpan>,
}

impl Highlighter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn clear(&mut self) {
        self.spans.clear();
    }

    pub fn add_spans(&mut self, mut new_spans: Vec<HighlightSpan>) {
        self.spans.append(&mut new_spans);
        self.spans.sort_by_key(|s| (s.range.start, s.range.end));
    }

    pub fn definition_at(&self, cursor_char: usize) -> Option<&DefinitionSite> {
        let find_at = |pos: usize| {
            self.spans
                .iter()
                .find(|s| s.definition_site.is_some() && s.range.contains_exclusive(pos))
                .and_then(|s| s.definition_site.as_ref())
        };
        find_at(cursor_char).or_else(|| cursor_char.checked_sub(1).and_then(find_at))
    }

    pub fn on_insert(&mut self, pos: usize, len: usize) {
        self.spans
            .iter_mut()
            .for_each(|s| s.range.shift_insert(pos, len));
    }

    pub fn on_remove(&mut self, start: usize, len: usize) {
        self.spans
            .iter_mut()
            .for_each(|s| s.range.shift_remove(start, len));
        self.spans.retain(|s| !s.range.is_empty());
    }
}

pub fn style_for_aspects(aspects: &[String]) -> Option<Style> {
    for aspect in aspects {
        match aspect.as_str() {
            "keyword" => return Some(Style::default().fg(Color::Magenta).add_modifier(Modifier::BOLD)),
            "datatype" | "record" => return Some(Style::default().fg(Color::Blue).add_modifier(Modifier::BOLD)),
            "inductiveconstructor" | "coinductiveconstructor" => return Some(Style::default().fg(Color::Green)),
            "function" | "postulate" => return Some(Style::default().fg(Color::LightBlue)),
            "primitive" => return Some(Style::default().fg(Color::Cyan)),
            "bound" | "generalizable" => return Some(Style::default().fg(Color::White)),
            "field" | "projection" => return Some(Style::default().fg(Color::Yellow)),
            "module" => return Some(Style::default().fg(Color::LightMagenta)),
            "number" | "string" => return Some(Style::default().fg(Color::LightRed)),
            "comment" | "pragma" => return Some(Style::default().fg(Color::DarkGray).add_modifier(Modifier::ITALIC)),
            "unsolvedmeta" | "unsolvedconstraint" => {
                return Some(Style::default().fg(Color::Black).bg(Color::Yellow));
            }
            "terminationproblem" | "positivityproblem" | "error" => {
                return Some(Style::default().fg(Color::White).bg(Color::Red).add_modifier(Modifier::BOLD));
            }
            "symbol" => return Some(Style::default().fg(Color::Gray)),
            _ => {}
        }
    }
    None
}
