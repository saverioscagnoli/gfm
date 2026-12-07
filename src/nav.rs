use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::Path;
use std::path::PathBuf;
use std::sync::LazyLock;

use gpui::AppContext;

use crate::assets::Icon;

static FILE_ICONS_BY_EXT: phf::Map<&'static str, &'static str> = phf::phf_map! {
    "png" | "jpg" | "jpeg" | "jfif" | "jpe" | "webp" | "avif"
    | "heic" | "heif" | "jxl" | "bmp" | "tif" | "tiff" | "ico"
    | "tga" | "qoi" | "exr" | "hdr" | "pbm" | "pgm" | "ppm"
    => "file-image",

    "svg" | "svgz" => "file-image",

    "dng" | "cr2" | "cr3" | "nef" | "nrw" | "arw" | "srf"
    | "raf" | "orf" | "rw2" | "pef" | "srw"
    => "file-image",

    "gif" | "apng" => "file-play",

    "mp4" | "m4v" | "mkv" | "webm" | "mov" | "qt" | "avi"
    | "wmv" | "flv" | "f4v" | "mpg" | "mpeg" | "m2v" | "m1v"
    | "ogv" | "3gp" | "3g2" | "mts" | "m2ts" | "vob" | "mxf"
    | "asf" | "rm" | "rmvb" | "y4m"
    => "file-video-camera",

    "zip" | "7z" | "rar" | "tar" => "file-archive",

    "txt" | "text" | "log" | "nfo" | "asc" | "pdf" |
    "md" | "markdown" | "mdown" | "mkd" | "rst"
    | "adoc" | "asciidoc" | "org" | "docx" => "file-text",

    "conf" | "cfg" | "cnf" | "ini" | "toml" | "properties"
    | "prefs" | "config" | "env" | "editorconfig" => "file-cog",

    "rs" | "go" | "c" | "h" | "cc" | "cpp" | "cxx" | "hh" | "hpp" | "hxx" | "json"
    | "zig" | "swift" | "asm" | "s" | "js" | "mjs" | "cjs" | "jsx" | "ts" | "cts"
    | "tsx" | "vue" | "svelte" | "astro" | "html" | "htm" | "css" | "scss" | "sass"
    | "less" | "py" | "pyi" | "pyw" | "rb" | "php" | "lua" | "pl" | "pm" | "sh"
    | "bash" | "zsh" | "fish" | "ps1" | "psm1" | "bat" | "cmd" | "java" | "kt"
    | "kts" | "scala" | "groovy" | "clj" | "cljs" | "cljc" | "cs" | "fs" | "fsx"
    | "vb" | "dart" | "ex" | "exs" | "erl" | "hrl" | "hs" | "ml" | "mli" | "r"
    | "jl" | "sql" => "file-braces",
};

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
        let name = match self.kind {
            EntryKind::Directory => "folder",
            EntryKind::File => self
                .ext
                .as_deref()
                .and_then(|ext| FILE_ICONS_BY_EXT.get(ext))
                .copied()
                .unwrap_or("file"),
        };

        Icon::new(name)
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
