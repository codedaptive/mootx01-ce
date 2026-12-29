use super::*;

/// The decision already made; tests inject it. `finding` is the marker's
/// finding the not-serving line names (`ResidentFinding::not_serving_line`;
/// None prints the line without a marker detail). `None` only when the daemon
/// would not stop, in which case nothing in the sequence runs.
pub(crate) fn hold_resident_serving<T>(
    resident_serves: bool,
    finding: Option<&ResidentFinding>,
    daemon: &dyn DaemonControl,
    sequence: impl FnOnce() -> T,
) -> Option<T> {
    struct Held;
    impl Drop for Held {
        fn drop(&mut self) { HELD_BY_ENCLOSING_HOLD.with(|h| h.set(false)); }
    }
    if !resident_serves {
        println!("{}", ResidentFinding::not_serving_line(finding, agents_held_by_upgrade()));
        HELD_BY_ENCLOSING_HOLD.with(|h| h.set(true));
        let _held = Held;
        return Some(sequence());
    }
    let was_running = daemon.is_running();
    if was_running && !daemon.stop() {
        println!("  ✗ estate migration failed — the resident daemon would not stop, so no step ran");
        return None;
    }
    let out = {
        HELD_BY_ENCLOSING_HOLD.with(|h| h.set(true));
        let _held = Held;
        sequence()
    };
    if was_running {
        let _ = daemon.start();
    }
    Some(out)
}
