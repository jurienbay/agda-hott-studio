use crate::buffer::{discover_agda_files, BufferManager};
use crate::picker::Picker;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct FileEntry {
    pub path: PathBuf,
    pub is_open: bool,
    pub is_dirty: bool,
}

pub type FileSwitcher = Picker<FileEntry>;

pub fn build_file_switcher(buffers: &BufferManager) -> FileSwitcher {
    let mut seen = HashSet::new();
    let mut items = Vec::new();

    for (buf, _) in buffers.iter_tabs() {
        let canon = std::fs::canonicalize(&buf.file_path).unwrap_or_else(|_| buf.file_path.clone());
        seen.insert(canon);
        items.push(FileEntry {
            path: buf.file_path.clone(),
            is_open: true,
            is_dirty: buf.dirty,
        });
    }

    for disk_path in discover_agda_files(Path::new(".")) {
        let canon = std::fs::canonicalize(&disk_path).unwrap_or_else(|_| disk_path.clone());
        if seen.insert(canon) {
            items.push(FileEntry {
                path: disk_path,
                is_open: false,
                is_dirty: false,
            });
        }
    }

    Picker::new(items, |e| e.path.to_string_lossy().into_owned())
}

pub fn resolve_switcher_target(switcher: &FileSwitcher) -> Option<PathBuf> {
    let typed = switcher.query.trim();
    if !typed.is_empty() {
        let mut p = PathBuf::from(typed);
        if p.extension().is_none() {
            p.set_extension("agda");
        }
        if let Some(selected) = switcher.selected() {
            if selected.path == p || selected.path.to_string_lossy().contains(typed) {
                return Some(selected.path.clone());
            }
        }
        return Some(p);
    }
    switcher.selected().map(|e| e.path.clone())
}
