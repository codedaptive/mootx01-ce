// write: writes one `[QueueKit]` line to stderr (SPEC B-6, R-68).

#[cfg(test)]
use super::tap;

/// The prefix every QueueKit stderr line carries.
const PREFIX: &str = "[QueueKit]";

/// Write `line` to stderr as `[QueueKit] <line>`. Under test, a `capture` on
/// this thread also receives the full line.
pub(crate) fn write(line: &str) {
    let full = format!("{PREFIX} {line}");
    eprintln!("{full}");
    #[cfg(test)]
    tap::record(&full);
}
