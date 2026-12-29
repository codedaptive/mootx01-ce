// codechi:test zut
// Contract tests for complete model file sets.

use super::FileSet;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

struct ScratchDir(PathBuf);

impl ScratchDir {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "corpus-file-set-{}-{}",
            std::process::id(),
            NEXT_DIR.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn all_files_and_graph_directory_present() {
    let dir = ScratchDir::new();
    fs::write(dir.0.join("vocab.txt"), b"").unwrap();
    fs::write(dir.0.join("config.json"), b"").unwrap();
    fs::create_dir(dir.0.join("graph")).unwrap();
    let set = FileSet { files: &["vocab.txt", "config.json"], graph_dir: Some("graph") };
    assert!(set.is_present(&dir.0));
}

#[test]
fn missing_file_is_not_present() {
    let dir = ScratchDir::new();
    fs::write(dir.0.join("vocab.txt"), b"").unwrap();
    fs::create_dir(dir.0.join("graph")).unwrap();
    let set = FileSet { files: &["vocab.txt", "config.json"], graph_dir: Some("graph") };
    assert!(!set.is_present(&dir.0));
}

#[test]
fn missing_graph_directory_is_not_present() {
    let dir = ScratchDir::new();
    fs::write(dir.0.join("vocab.txt"), b"").unwrap();
    let set = FileSet { files: &["vocab.txt"], graph_dir: Some("graph") };
    assert!(!set.is_present(&dir.0));
}

#[test]
fn graph_path_as_regular_file_is_not_present() {
    let dir = ScratchDir::new();
    fs::write(dir.0.join("vocab.txt"), b"").unwrap();
    fs::write(dir.0.join("graph"), b"").unwrap();
    let set = FileSet { files: &["vocab.txt"], graph_dir: Some("graph") };
    assert!(!set.is_present(&dir.0));
}

#[test]
fn all_files_present_without_graph_directory() {
    let dir = ScratchDir::new();
    fs::write(dir.0.join("vocab.txt"), b"").unwrap();
    fs::write(dir.0.join("config.json"), b"").unwrap();
    let set = FileSet { files: &["vocab.txt", "config.json"], graph_dir: None };
    assert!(set.is_present(&dir.0));
}
