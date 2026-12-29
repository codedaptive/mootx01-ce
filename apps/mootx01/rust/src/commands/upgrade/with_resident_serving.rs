use super::*;

/// The decision already made: `resident_serves` says whether a live resident
/// serves the estate the step will open, and `finding` is the marker's finding
/// the not-serving line names (`ResidentFinding::not_serving_line`; None
/// prints the line without a marker detail). Tests inject both directly.
///
/// Resident serving: capture whether the daemon is running, stop it —
/// single-writer discipline, because the step opens the estate SQLite the
/// daemon has open — run `work`, then start the daemon again if it was
/// running. The restart happens on every outcome of `work`, so a failed step
/// never leaves the daemon down.
pub(crate) fn with_resident_serving<T>(
    resident_serves: bool,
    finding: Option<&ResidentFinding>,
    step: &str,
    daemon: &dyn DaemonControl,
    work: impl FnOnce() -> T,
) -> Option<T> {
    if HELD_BY_ENCLOSING_HOLD.with(|h| h.get()) {
        return Some(work());
    }
    if !resident_serves {
        println!("{}", ResidentFinding::not_serving_line(finding, agents_held_by_upgrade()));
        return Some(work());
    }
    let was_running = daemon.is_running();
    if was_running && !daemon.stop() {
        println!(
            "  ✗ {step} failed — the resident daemon would not stop, so the step did not run"
        );
        return None;
    }
    let out = work();
    if was_running {
        let _ = daemon.start();
    }
    Some(out)
}
