use std::path::{Path, PathBuf};

use crate::cached_graph_entries;
use crate::OnnxRuntimeError;

pub fn remove_cached_graph(cache_dir: &Path, graph: &Path) -> Result<usize, OnnxRuntimeError> {
    let mut removed = 0;
    let mut failures: Vec<(PathBuf, String)> = Vec::new();
    for path in cached_graph_entries(cache_dir, graph)? {
        match std::fs::remove_dir_all(&path) {
            Ok(()) => removed += 1,
            Err(e) => failures.push((path, e.to_string())),
        }
    }
    if failures.is_empty() { Ok(removed) } else { Err(OnnxRuntimeError::CacheDirNotRemoved { entries: failures }) }
}

#[cfg(test)]
#[path = "remove_cached_graph_tests.rs"]
mod tests;
