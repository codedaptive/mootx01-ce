//! Helpers that more than one integration-test module uses. The module is declared once,
//! in `tests/main.rs`, so every module reaches the one copy as `crate::common::<name>`.

/// Prints a `SKIPPED` line on the process's stderr. It writes through `io::stderr()`
/// because libtest captures `eprintln!` from a passing test and drops it, which would
/// hide the skip. The tests program is a separate crate from the library, so this
/// copies the helper in `src/announce_skip.rs` because it cannot import it.
pub(crate) fn announce_skip(test: &str, reason: &str) {
    use std::io::Write;
    let _ = writeln!(std::io::stderr(), "SKIPPED {test}: {reason}");
}
