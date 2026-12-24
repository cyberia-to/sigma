//! The database of one owner: a directory beside the app, never inside it.
//! `positions.csv` is the state; `movements.csv`, `flows.csv`, `history/`,
//! `backup/`, the price cache and the keys of the readers lie next to it.
//!
//! The directory is named once at start: `--db <dir>`, else the directory of
//! the positions file given by path, else `SIGMA_DB`, else `~/my-sigma`.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

static DIR: OnceLock<PathBuf> = OnceLock::new();

pub const POSITIONS: &str = "positions.csv";

fn fallback() -> PathBuf {
    if let Ok(dir) = std::env::var("SIGMA_DB") {
        if !dir.trim().is_empty() {
            return PathBuf::from(dir);
        }
    }
    dirs::home_dir().unwrap_or_else(|| PathBuf::from(".")).join("my-sigma")
}

/// Name the database; the first call wins.
pub fn set(dir: PathBuf) {
    let _ = DIR.set(dir);
}

pub fn dir() -> PathBuf {
    DIR.get_or_init(fallback).clone()
}

pub fn file(name: &str) -> PathBuf {
    dir().join(name)
}

/// What the command line named: `[--db <dir>] [positions file]`. Returns the
/// positions file and leaves the other arguments in place.
pub fn from_args(args: &mut Vec<String>) -> Result<PathBuf, String> {
    let mut named: Option<PathBuf> = None;
    if let Some(at) = args.iter().position(|a| a == "--db") {
        if at + 1 >= args.len() {
            return Err("--db takes a directory".into());
        }
        named = Some(PathBuf::from(args.remove(at + 1)));
        args.remove(at);
    }
    let file = args
        .iter()
        .position(|a| !a.starts_with("--") && a.ends_with(".csv"))
        .map(|at| PathBuf::from(args.remove(at)));
    match (named, &file) {
        (Some(dir), _) => set(dir),
        (None, Some(f)) => {
            let parent = f.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
            set(parent.to_path_buf())
        }
        (None, None) => {}
    }
    Ok(file.unwrap_or_else(|| file_default()))
}

fn file_default() -> PathBuf {
    file(POSITIONS)
}
