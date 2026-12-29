// pool_reducer/move_file.rs — move_file, a best-effort move into a target directory.

use std::fs;
use std::path::Path;

/// Moves `src` to `target_dir/filename`. On failure, prints to stderr and
/// leaves the file in place (never panics; the pool remains safe).
pub(super) fn move_file(src: &Path, target_dir: &Path) {
    let file_name = match src.file_name() {
        Some(n) => n,
        None => return,
    };
    let dest = target_dir.join(file_name);
    // If dest already exists (e.g. from a previous partial run), remove it
    // first so the rename/copy succeeds.
    if dest.exists() {
        let _ = fs::remove_file(&dest);
    }
    // Attempt rename first (cheap, same filesystem). Fall back to copy+delete
    // if rename fails (e.g. cross-device).
    if fs::rename(src, &dest).is_err() {
        match fs::read(src) {
            Ok(data) => {
                if fs::write(&dest, data).is_ok() {
                    let _ = fs::remove_file(src);
                } else {
                    eprintln!(
                        "pool reducer: could not move {:?} to {:?}",
                        src.file_name().unwrap_or_default(),
                        target_dir
                    );
                }
            }
            Err(e) => eprintln!(
                "pool reducer: could not move {:?} to {:?}: {}",
                src.file_name().unwrap_or_default(),
                target_dir,
                e
            ),
        }
    }
}
