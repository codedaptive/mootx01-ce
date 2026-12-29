// append: one write of log lines to the signal log file.

use std::io::Write;

/// Append `lines` to the log at `path` in one write, creating the file when
/// absent. A failure is printed once per call and swallowed.
pub(crate) fn append(path: &str, lines: &[String]) {
    if lines.is_empty() { return; }
    let payload = lines.join("\n") + "\n";
    let result = std::fs::OpenOptions::new().create(true).append(true).open(path)
        .and_then(|mut f| f.write_all(payload.as_bytes()));
    if let Err(e) = result {
        eprintln!("RecallSignalLog: append to {path} failed: {e}");
    }
}
