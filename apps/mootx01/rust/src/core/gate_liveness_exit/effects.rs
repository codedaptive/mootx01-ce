//! core/gate_liveness_exit/effects.rs — the process-touching steps of the gate
//! liveness exit (thread hand-off, fatal line, last-exit report, marker
//! removal, exit), replaceable by tests.

use std::io;
use std::path::Path;
use std::sync::Arc;

/// The process-touching steps of the exit, replaceable by tests.
#[derive(Clone)]
pub struct Effects {
    /// Runs the exit off the calling thread.
    pub hand_off: Arc<dyn Fn(Box<dyn FnOnce() + Send>) + Send + Sync>,
    /// Writes the fatal line.
    pub log: Arc<dyn Fn(&str) + Send + Sync>,
    /// Writes the last-exit report line.
    pub write_report: Arc<dyn Fn(&str) + Send + Sync>,
    /// Removes one marker file.
    pub remove_file: Arc<dyn Fn(&Path) + Send + Sync>,
    /// Ends the process with the code.
    pub terminate: Arc<dyn Fn(i32) + Send + Sync>,
}

impl Effects {
    /// The steps built on the given primitives. A report line that cannot be
    /// written, or a marker that cannot be removed, is logged through
    /// `log_line` and the exit goes on: a broken stdout must not stop the
    /// marker removal or the exit. A marker that is already gone is not
    /// logged.
    pub fn live(
        detach: impl Fn(Box<dyn FnOnce() + Send>) + Send + Sync + 'static,
        log_line: impl Fn(&str) + Send + Sync + 'static,
        write_standard_output: impl Fn(&[u8]) -> io::Result<()> + Send + Sync + 'static,
        remove_item: impl Fn(&Path) -> io::Result<()> + Send + Sync + 'static,
        exit_process: impl Fn(i32) + Send + Sync + 'static,
    ) -> Effects {
        let log: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(log_line);
        let report_log = Arc::clone(&log);
        let remove_log = Arc::clone(&log);
        Effects {
            hand_off: Arc::new(detach),
            log,
            write_report: Arc::new(move |line: &str| {
                if let Err(err) = write_standard_output(format!("{line}\n").as_bytes()) {
                    report_log(&format!("gate-liveness: last-exit report not written: {err}"));
                }
            }),
            remove_file: Arc::new(move |path: &Path| match remove_item(path) {
                Err(err) if err.kind() != io::ErrorKind::NotFound => {
                    remove_log(&format!("gate-liveness: marker not removed: {}: {err}", path.display()));
                }
                _ => {}
            }),
            terminate: Arc::new(exit_process),
        }
    }
}

#[cfg(test)]
#[path = "effects_tests.rs"]
mod tests;
