// A byte snapshot of a directory tree, to show a step created, removed or rewrote nothing.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::estate_files::read_bytes;

/// Every entry under `root` with its bytes (None for a directory; for a symbolic link, the
/// bytes of the path it points at, so a dangling link is recorded too), keyed by its path
/// relative to `root`. Two snapshots that match mean nothing was created, removed or rewritten.
pub(super) fn snapshot(root: &Path) -> BTreeMap<PathBuf, Option<Vec<u8>>> {
    let mut out = BTreeMap::new();
    collect(root, root, &mut out);
    out
}

fn collect(root: &Path, dir: &Path, out: &mut BTreeMap<PathBuf, Option<Vec<u8>>>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries {
        let path = entry.expect("read a directory entry").path();
        let relative = path.strip_prefix(root).expect("entries sit under the root").to_path_buf();
        let meta = std::fs::symlink_metadata(&path).expect("stat an entry");
        if meta.file_type().is_symlink() {
            let target = std::fs::read_link(&path).expect("read a link");
            out.insert(relative, Some(target.to_string_lossy().into_owned().into_bytes()));
        } else if meta.is_dir() {
            out.insert(relative, None);
            collect(root, &path, out);
        } else {
            out.insert(relative, Some(read_bytes(&path)));
        }
    }
}
