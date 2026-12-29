use std::path::{Path, PathBuf};

use crate::graph_path_bytes::graph_path_bytes;
use crate::OnnxRuntimeError;

pub fn cached_graph_entries(cache_dir: &Path, graph: &Path) -> Result<Vec<PathBuf>, OnnxRuntimeError> {
    let entries = match std::fs::read_dir(cache_dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(vec![]),
        Err(e) => {
            return Err(OnnxRuntimeError::CacheDirNotListed { path: cache_dir.to_path_buf(), message: e.to_string() })
        }
    };
    let Some(want) = graph_path_bytes(graph) else { return Ok(vec![]) };
    let mut found: Vec<PathBuf> =
        entries.filter_map(Result::ok).filter(|entry| holds_graph(entry, want)).map(|entry| entry.path()).collect();
    found.sort();
    Ok(found)
}

fn holds_graph(entry: &std::fs::DirEntry, want: &[u8]) -> bool {
    let name = entry.file_name().to_string_lossy().into_owned();
    let Ok(kind) = entry.file_type() else { return false };
    if !kind.is_dir() || name.is_empty() || !name.bytes().all(|b| b.is_ascii_digit()) { return false; }
    let named = entry.path().join("model.txt");
    let Ok(meta) = std::fs::symlink_metadata(&named) else { return false };
    if !meta.file_type().is_file() || meta.len() != want.len() as u64 { return false; }
    std::fs::read(&named).is_ok_and(|content| content == want)
}

#[cfg(test)]
#[path = "cached_graph_entries_tests.rs"]
mod tests;
