use std::fs;
use std::io;
use std::path::Path;
use std::path::PathBuf;

use gpui::AppContext;

use crate::assets::Icon;

static FILE_ICONS_BY_EXT: phf::Map<&'static str, &'static str> = phf::phf_map! {
    "png" | "jpg" | "jpeg" | "jfif" | "jpe" | "jp2" | "j2k" | "jpx"
    | "webp" | "avif" | "heic" | "heif" | "jxl" | "bmp" | "dib"
    | "tif" | "tiff" | "ico" | "icns" | "cur" | "tga" | "qoi" | "exr"
    | "hdr" | "pbm" | "pgm" | "ppm" | "pnm" | "pam" | "xbm" | "xpm"
    | "svg" | "svgz" | "eps" | "ai" | "psd" | "psb" | "xcf" | "kra" | "ora"
    | "dng" | "cr2" | "cr3" | "crw" | "nef" | "nrw" | "arw" | "srf" | "sr2"
    | "raf" | "orf" | "rw2" | "pef" | "srw" | "x3f" | "3fr" | "iiq"
    => "file-image",

    "gif" | "apng" | "mng" | "ani"
    => "file-play",

    "mp4" | "m4v" | "mkv" | "webm" | "mov" | "qt" | "avi" | "divx"
    | "wmv" | "flv" | "f4v" | "mpg" | "mpeg" | "mpe" | "m2v" | "m1v"
    | "ogv" | "3gp" | "3g2" | "mts" | "m2ts" | "m2t" | "vob" | "mxf"
    | "asf" | "rm" | "rmvb" | "y4m" | "mjpeg" | "mjpg" | "dv"
    | "h264" | "264" | "h265" | "265" | "hevc" | "ivf"
    => "file-video-camera",

    "zip" | "zipx" | "7z" | "rar" | "tar" | "cpio" | "pax" | "ar" | "xar"
    | "cab" | "gz" | "bz" | "bz2" | "xz" | "zst" | "zstd" | "z" | "lz"
    | "lz4" | "lzma" | "lzo" | "br" | "tgz" | "taz" | "tbz" | "tbz2"
    | "tb2" | "txz" | "tlz" | "tzst" | "ace" | "arc" | "arj" | "lha"
    | "lzh" | "zoo" | "sit" | "sitx" | "shar"
    | "deb" | "udeb" | "rpm" | "apk" | "aab" | "ipa" | "whl" | "gem"
    | "crate" | "nupkg" | "vsix" | "xpi" | "jar" | "war" | "ear"
    => "file-archive",

    "txt" | "text" | "log" | "nfo" | "asc" | "md" | "markdown" | "mdown"
    | "mkd" | "mkdn" | "rst" | "adoc" | "asciidoc" | "org" | "rtf"
    | "pdf" | "doc" | "docx" | "docm" | "dotx" | "odt" | "ott" | "fodt"
    | "pages" | "epub" | "mobi" | "azw" | "azw3" | "fb2" | "djvu" | "djv"
    | "tex" | "ltx" | "bib" | "srt" | "vtt" | "ssa" | "ass"
    => "file-text",

    "conf" | "cfg" | "cnf" | "ini" | "toml" | "yaml" | "yml" | "properties"
    | "prefs" | "config" | "env" | "editorconfig" | "plist" | "desktop"
    | "service" | "socket" | "timer" | "mount" | "automount" | "target"
    | "network" | "netdev" | "link" | "rules" | "reg" | "inf"
    => "file-cog",

    "rs" | "go" | "c" | "h" | "cc" | "cpp" | "cxx" | "hh" | "hpp" | "hxx"
    | "inl" | "ipp" | "ixx" | "cppm" | "m" | "mm" | "cu" | "cuh"
    | "zig" | "swift" | "asm" | "s" | "nasm" | "v" | "sv" | "vhd" | "vhdl"
    | "js" | "mjs" | "cjs" | "jsx" | "ts" | "cts" | "tsx" | "vue" | "svelte"
    | "astro" | "html" | "htm" | "xhtml" | "css" | "scss" | "sass" | "less"
    | "json" | "jsonc" | "json5" | "jsonl" | "ndjson" | "xml" | "xsd"
    | "xsl" | "xslt" | "graphql" | "gql" | "proto" | "sql"
    | "py" | "pyi" | "pyw" | "pyx" | "pxd" | "rb" | "erb" | "php" | "phtml"
    | "lua" | "luau" | "pl" | "pm" | "raku" | "sh" | "bash" | "zsh" | "fish"
    | "ksh" | "csh" | "tcsh" | "ps1" | "psm1" | "bat" | "cmd"
    | "java" | "kt" | "kts" | "scala" | "groovy" | "gradle" | "clj" | "cljs"
    | "cljc" | "cs" | "csx" | "fs" | "fsi" | "fsx" | "vb" | "dart"
    | "ex" | "exs" | "erl" | "hrl" | "hs" | "lhs" | "ml" | "mli" | "elm"
    | "r" | "jl" | "lisp" | "el" | "scm" | "rkt" | "cl" | "nim" | "nix"
    | "f" | "f90" | "f95" | "pas" | "adb" | "ads" | "sol" | "gd"
    | "glsl" | "vert" | "frag" | "hlsl" | "wgsl" | "cmake" | "mk"
    | "tf" | "hcl" | "awk" | "sed" | "diff" | "patch"
    => "file-braces",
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
