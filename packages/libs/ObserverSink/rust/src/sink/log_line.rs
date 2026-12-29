//! `log_line`: the sink's best-effort stderr writer.

/// Write one log line (`args` then `\n`) to stderr, best effort.
///
/// `eprintln!` panics when the write fails, for example with EPIPE when stderr
/// is a pipe whose reader has exited (the Rust runtime ignores SIGPIPE, so the
/// write returns the error instead of killing the process). The sink runs on
/// the emitter's thread and must never panic it (I-3), so a failed write is
/// dropped: losing a log line is preferable to unwinding into the emitter.
/// The bytes written are the ones `eprintln!` would write.
pub(super) fn log_line(args: std::fmt::Arguments<'_>) {
    use std::io::Write;
    let _ = writeln!(std::io::stderr().lock(), "{args}");
}
