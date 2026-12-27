use crate::buffer::{discover_agda_files, BufferManager};
use crate::picker::Picker;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct FileChoice {
    pub path: PathBuf,
    pub is_open: bool,
    pub is_dirty: bool,
}

pub type FileSwitcher = Picker<FileChoice>;

pub fn build_file_switcher(manager: &BufferManager) -> FileSwitcher {
    let mut items: Vec<FileChoice> = manager
        .buffers
        .iter()
        .map(|b| FileChoice {
            path: b.file_path.clone(),
            is_open: true,
            is_dirty: b.dirty,
        })
        .collect();

    for disk_path in discover_agda_files(Path::new(".")) {
        if !items.iter().any(|it| it.path == disk_path) {
            items.push(FileChoice {
                path: disk_path,
                is_open: false,
                is_dirty: false,
            });
        }
    }

    Picker::new(items, |item| item.path.to_string_lossy().into_owned())
}

pub fn resolve_switcher_target(switcher: &FileSwitcher) -> Option<PathBuf> {
    if let Some(chosen) = switcher.selected() {
        return Some(chosen.path.clone());
    }
    let trimmed = switcher.query.trim();
    if trimmed.is_empty() {
        return None;
    }
    let mut pb = PathBuf::from(trimmed);
    if pb.extension().is_none() {
        pb.set_extension("agda");
    }
    Some(pb)
}
