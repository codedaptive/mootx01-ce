//! Announces a skipped test on stderr.

/// Print a `SKIPPED` line for a test that does not run its body. The line goes to
/// the process's stderr through `io::stderr()`, not through `eprintln!`: libtest
/// captures `eprintln!` output from a passing test and drops it, so a skip
/// announced that way is invisible in a default run.
#[cfg(test)]
pub(crate) fn announce_skip(test: &str, reason: &str) {
    use std::io::Write;
    let _ = writeln!(std::io::stderr(), "SKIPPED {test}: {reason}");
}
