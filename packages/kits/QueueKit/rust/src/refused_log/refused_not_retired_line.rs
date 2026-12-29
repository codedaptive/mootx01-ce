// refused_not_retired_line: the line for a refused job file whose move to done/ failed (SPEC B-6).

use super::escaped;

/// The line a Filesystem drain writes for a failed move to `done/`. The caller
/// silences ENOENT only when the source is gone (another drainer retired it).
/// Only the escaped name and errno are logged.
pub(crate) fn refused_not_retired_line(name: &str, errno: Option<i32>) -> String {
    let name = escaped(name);
    match errno {
        // EEXIST = 17 on macOS and Linux, the native no-replace platforms.
        Some(17) => format!("refused job file not retired: done/ already holds {name}"),
        Some(n) => format!("refused job file not retired: move to done/ failed (errno {n}) for {name}"),
        None => format!("refused job file not retired: move to done/ failed (no errno) for {name}"),
    }
}
