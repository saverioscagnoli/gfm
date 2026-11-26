use gpui::IntoElement;
use std::{fs, io, os::unix::fs::MetadataExt, path::PathBuf};

use crate::assets::icon;

#[derive(Debug, Clone, Copy)]
pub enum EntryKind {
    File,
    Directory,
}

pub struct Entry {
    path: PathBuf,
    name: String,
    ext: Option<String>,
    kind: EntryKind,
    size: u64,
}

impl Entry {
    pub fn from_dir_entry(e: fs::DirEntry) -> io::Result<Self> {
        let meta = e.metadata()?;
        let path = e.path();
        let name = e.file_name().to_string_lossy().to_string();
        let ext = path.extension().map(|e| e.to_string_lossy().to_string());
        let kind = if meta.is_dir() {
            EntryKind::Directory
        } else {
            EntryKind::File
        };

        let size = meta.size();

        Ok(Self {
            path,
            name,
            ext,
            kind,
            size,
        })
    }

    pub fn path(&self) -> &PathBuf {
        &self.path
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn ext(&self) -> Option<&str> {
        self.ext.as_deref()
    }

    pub fn kind(&self) -> EntryKind {
        self.kind
    }

    pub fn icon(&self) -> impl IntoElement {
        match self.kind {
            EntryKind::File => icon("file.svg"),
            EntryKind::Directory => icon("folder.svg"),
        }
    }
}
