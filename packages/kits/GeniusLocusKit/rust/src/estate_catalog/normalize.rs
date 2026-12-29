// normalize: lexical path normalisation, never touching the filesystem.

use std::path::Component;
use std::path::Path;
use std::path::PathBuf;

/// Lexical normalisation: drop `.` components and resolve `..` against the
/// component before it, never touching the filesystem. `remove_manifest`
/// compares directories with `lexical_directory_key` instead.
pub(crate) fn normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                if !out.pop() {
                    out.push("..");
                }
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}
