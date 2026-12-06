use std::fs;
use std::io;
use std::path::Path;
use std::path::PathBuf;

use gpui::AppContext;
use traccia::error;

pub fn list_dir<P>(path: P, cx: &mut gpui::App) -> gpui::Task<io::Result<Vec<PathBuf>>>
where
    P: AsRef<Path>,
{
    let path = path.as_ref().to_path_buf();

    cx.background_spawn(async move { fs::read_dir(&path)?.map(|e| e.map(|e| e.path())).collect() })
}

pub struct Navigation {
    pub path: PathBuf,
    pub entries: Vec<PathBuf>,
    pub loading: bool,
}

impl Default for Navigation {
    fn default() -> Self {
        Self {
            path: None.unwrap_or_else(|| PathBuf::from("/")),
            entries: Vec::new(),
            loading: true,
        }
    }
}
