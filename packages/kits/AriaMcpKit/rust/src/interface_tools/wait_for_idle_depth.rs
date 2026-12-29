//! `wait_for_idle_depth`: the idle-or-stall wait over any queue-depth probe.

/// The wait of `wait_for_encode_idle` over any `(pending, in_flight)` probe, so
/// the stall rule is testable without a live queue.
pub(super) fn wait_for_idle_depth(
    mut depth: impl FnMut() -> Result<(usize, usize), ()>,
    stall_window: std::time::Duration,
) -> bool {
    let mut lowest_outstanding = usize::MAX;
    let mut last_progress = std::time::Instant::now();
    loop {
        match depth() {
            Ok((0, 0)) => return true,
            Ok((pending, in_flight)) => {
                let outstanding = pending + in_flight;
                if outstanding < lowest_outstanding {
                    lowest_outstanding = outstanding;
                    last_progress = std::time::Instant::now();
                } else if last_progress.elapsed() >= stall_window {
                    eprintln!(
                        "[reindex] encode queue made no progress for {}s with {outstanding} job(s) outstanding — not waiting further; the jobs stay queued for the next drainer",
                        stall_window.as_secs()
                    );
                    return false;
                }
                std::thread::sleep(std::time::Duration::from_millis(200));
            }
            Err(()) => return false, // depth probe fault — stop rather than spin
        }
    }
}
