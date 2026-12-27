use crate::picker::Picker;
use ropey::Rope;

#[derive(Debug, Clone)]
pub struct SymbolDecl {
    pub name: String,
    pub kind: &'static str,
    pub detail: String,
    pub line_idx: usize,
    pub char_offset: usize,
}

pub type OutlinePicker = Picker<SymbolDecl>;

pub fn build_outline_picker(rope: &Rope) -> OutlinePicker {
    Picker::new(scan_declarations(rope), |item| {
        format!("{} {}", item.name, item.detail)
    })
}

pub fn scan_declarations(rope: &Rope) -> Vec<SymbolDecl> {
    let mut items = Vec::new();
    for line_idx in 0..rope.len_lines() {
        let raw = rope.line(line_idx).to_string();
        let line = raw.trim_end_matches(&['\r', '\n'][..]);
        if line.is_empty()
            || line.starts_with(' ')
            || line.starts_with('\t')
            || line.starts_with("--")
            || line.starts_with("{-")
        {
            continue;
        }

        let char_offset = rope.line_to_char(line_idx);
        let keyword_prefix = [("data ", "data"), ("record ", "rec"), ("module ", "mod")]
            .into_iter()
            .find_map(|(kw, kind)| {
                line.strip_prefix(kw)
                    .and_then(|rest| rest.split_whitespace().next())
                    .map(|name| (name, kind))
            });

        if let Some((name, kind)) = keyword_prefix {
            items.push(SymbolDecl {
                name: name.to_string(),
                kind,
                detail: line.to_string(),
                line_idx,
                char_offset,
            });
        } else if matches!(line, "postulate" | "abstract" | "private" | "mutual") {
            items.push(SymbolDecl {
                name: line.to_string(),
                kind: "blk",
                detail: line.to_string(),
                line_idx,
                char_offset,
            });
        } else if let Some((lhs, rhs)) = line.split_once(" : ") {
            let name = lhs.trim();
            if !name.is_empty()
                && !name.starts_with("open ")
                && !name.starts_with("import ")
                && !name.starts_with("variable")
            {
                items.push(SymbolDecl {
                    name: name.to_string(),
                    kind: "fn",
                    detail: format!(": {}", rhs.trim()),
                    line_idx,
                    char_offset,
                });
            }
        }
    }
    items
}
