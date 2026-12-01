use std::{
    fs, io,
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub enum EntryKind {
    File,
    Directory,
}

impl EntryKind {
    pub fn from_meta(meta: &fs::Metadata) -> Self {
        if meta.is_dir() {
            return Self::Directory;
        }

        Self::File
    }

    pub fn icon(&self) -> &'static str {
        match self {
            Self::File => "file.svg",
            Self::Directory => "folder.svg",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Entry {
    path: PathBuf,
    name: String,
    kind: EntryKind,
    size: u64,
}

impl Entry {
    fn from_fs(e: fs::DirEntry) -> io::Result<Self> {
        let meta = e.metadata()?;
        let name = e.file_name().to_string_lossy().to_string();
        let kind = EntryKind::from_meta(&meta);

        Ok(Self {
            path: e.path(),
            name,
            kind,
            size: meta.size(),
        })
    }

    #[inline]
    pub fn path(&self) -> &Path {
        &self.path
    }

    #[inline]
    pub fn name(&self) -> &str {
        &self.name
    }

    #[inline]
    pub fn kind(&self) -> EntryKind {
        self.kind
    }

    #[inline]
    pub fn is_dir(&self) -> bool {
        self.kind == EntryKind::Directory
    }
}

pub fn list<P: AsRef<Path>>(path: P) -> io::Result<Vec<Entry>> {
    fs::read_dir(&path)?
        .map(|e| e.map(|e| Entry::from_fs(e))?)
        .collect::<io::Result<Vec<_>>>()
}
