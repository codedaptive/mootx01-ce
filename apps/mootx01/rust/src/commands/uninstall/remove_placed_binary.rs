use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

pub(super) fn remove_placed_binary(tree: &Path) -> io::Result<Vec<PathBuf>> {
    #[cfg_attr(not(unix), allow(unused_mut))]
    let mut left = Vec::new();
    #[cfg(unix)]
    if let Some(home) = tree.parent() {
        for wrapper in ["mootx01", "moot-mgr"] {
            let path = home.join(".local").join("bin").join(wrapper);
            match std::fs::symlink_metadata(&path) {
                Ok(meta) if meta.is_dir() => left.push(path),
                Ok(_) => ignore_not_found(std::fs::remove_file(&path))?,
                Err(e) => ignore_not_found(Err(e))?,
            }
        }
    }
    match std::fs::symlink_metadata(tree) {
        Ok(meta) if meta.is_dir() => std::fs::remove_dir_all(tree)?,
        Ok(meta) if meta.file_type().is_symlink() && !tree.exists() => {}
        Ok(_) => std::fs::remove_file(tree)?,
        Err(e) => ignore_not_found(Err(e))?,
    }
    Ok(left)
}

fn ignore_not_found(result: io::Result<()>) -> io::Result<()> {
    match result {
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
        other => other,
    }
}
