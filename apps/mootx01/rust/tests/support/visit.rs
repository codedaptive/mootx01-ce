//! Collect configuration file contents and modification times.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

pub(super) fn visit(root: &Path, dir: &Path, files: &mut BTreeMap<PathBuf, (Vec<u8>, SystemTime)>) {
    for entry in fs::read_dir(dir).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        let kind = entry.file_type().unwrap();
        if kind.is_dir() {
            visit(root, &path, files);
        } else {
            assert!(kind.is_file(), "unexpected non-file in configuration: {path:?}");
            files.insert(path.strip_prefix(root).unwrap().to_owned(),
                (fs::read(&path).unwrap(), entry.metadata().unwrap().modified().unwrap()));
        }
    }
}
