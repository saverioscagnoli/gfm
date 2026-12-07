use std::fs;
use std::io;
use std::path::Path;
use std::path::PathBuf;

use gpui::AppContext;

use crate::assets::Icon;

#[derive(Debug, Clone, Copy)]
pub enum EntryKind {
    File,
    Directory,
}

impl EntryKind {
    fn from_meta(meta: &fs::Metadata) -> Self {
        if meta.is_dir() {
            return Self::Directory;
        }

        Self::File
    }
}

#[derive(Debug, Clone)]
pub struct Entry {
    pub path: PathBuf,
    pub name: String,
    pub kind: EntryKind,
    pub ext: Option<String>,
}

impl Entry {
    pub fn from_fs_dir_enry(e: fs::DirEntry) -> io::Result<Self> {
        let meta = e.metadata()?;
        let path = e.path();
        let name = e.file_name().to_string_lossy().to_string();
        let kind = EntryKind::from_meta(&meta);
        let ext = path.extension().map(|e| e.to_string_lossy().to_string());

        Ok(Self {
            path,
            name,
            kind,
            ext,
        })
    }

    pub fn is_hidden(&self) -> bool {
        self.name.starts_with('.')
    }

    pub fn icon(&self) -> Icon {
        match self.kind {
            EntryKind::File => Icon::new("file"),
            EntryKind::Directory => Icon::new("folder"),
        }
    }
}

pub fn list_dir<P>(path: P, cx: &mut gpui::App) -> gpui::Task<io::Result<Vec<Entry>>>
where
    P: AsRef<Path>,
{
    let path = path.as_ref().to_path_buf();

    cx.background_spawn(async move {
        fs::read_dir(&path)?
            .map(|entry| entry.and_then(Entry::from_fs_dir_enry))
            .collect::<io::Result<Vec<Entry>>>()
    })
}

pub struct Navigation {
    pub path: PathBuf,
    pub entries: Vec<Entry>,
    pub loading: bool,
}

impl Default for Navigation {
    fn default() -> Self {
        Self {
            path: dirs::home_dir().unwrap_or_else(|| PathBuf::from("/")),
            entries: Vec::new(),
            loading: true,
        }
    }
}
