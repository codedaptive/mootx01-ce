// refused_file_line: the line for a refused job file retired to done/ (SPEC B-6).

use super::escaped;

/// The line a Filesystem drain writes once it has moved the refused job file
/// `name` to `done/`. It names the file, never its content.
pub(crate) fn refused_file_line(name: &str) -> String {
    format!("retired refused job file to done/: {}", escaped(name))
}
