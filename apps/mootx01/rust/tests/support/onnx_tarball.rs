use std::path::{Path, PathBuf};
use std::process::Command;

use model_runtime_kit::PinnedFile;
use sha2::{Digest, Sha256};

fn sha(bytes: &[u8]) -> String { Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect() }

pub fn tarball_of(root: &Path, name: &str, source: &Path) -> (PathBuf, Vec<PinnedFile>) {
    let path = root.join(format!("{name}.tar.gz"));
    assert!(Command::new("tar").arg("-czf").arg(&path).arg("-C").arg(source).arg(".").status().unwrap().success());
    let pins = model_runtime_kit::regular_files_under(source).unwrap().into_iter().map(|file| {
        let bytes = std::fs::read(source.join(&file)).unwrap();
        PinnedFile { path: file, sha256: sha(&bytes), bytes: bytes.len() as i64 }
    }).collect();
    (path, pins)
}
