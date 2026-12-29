// lexical_directory_key: the directory form `remove_manifest` compares.

use std::path::Component;
use std::path::Path;
use std::path::PathBuf;

/// The directory `remove_manifest` compares: `.` dropped, a `..` cancels the
/// normal component before it, and a `..` right after the root is dropped,
/// because the parent of the root is the root. A `..` at the start of a
/// relative path, after another `..`, or after a Windows drive prefix with no
/// root (`C:..`) stays. Lexical only: no filesystem access, no Unicode change.
pub(super) fn lexical_directory_key(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => match out.components().next_back() {
                Some(Component::Normal(_)) => {
                    out.pop();
                }
                Some(Component::RootDir) => {}
                _ => out.push(".."),
            },
            other => out.push(other.as_os_str()),
        }
    }
    out
}
