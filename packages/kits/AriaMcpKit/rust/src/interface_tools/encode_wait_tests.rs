// codechi:test zut
//! The stall rule of the encode-queue wait, over a scripted depth probe.
use super::wait_for_idle_depth::wait_for_idle_depth;
use std::time::Duration;

/// A queue nobody drains (outstanding count never falls) ends the wait on
/// the stall window instead of hanging.
#[test]
fn an_undrained_queue_ends_the_wait_on_the_stall_window() {
    let started = std::time::Instant::now();
    // The seam shortens the stall window; the production probe interval is
    // fixed at 200 ms, so the test still waits one probe interval.
    let idle = wait_for_idle_depth(|| Ok((3, 2)), Duration::from_millis(1));
    assert!(!idle, "a stalled queue is not idle");
    assert!(started.elapsed() < Duration::from_secs(30));
}

/// A queue that drains to empty returns idle; each fall resets the stall
/// clock, so a slow but moving drain is waited out.
#[test]
fn a_draining_queue_is_waited_out_to_idle() {
    let mut depths = vec![(0, 0), (1, 1), (2, 1), (3, 1)];
    let idle = wait_for_idle_depth(
        || Ok(depths.pop().expect("probe called after idle")),
        Duration::from_secs(5),
    );
    assert!(idle);
}

/// A failing depth probe stops the wait instead of spinning.
#[test]
fn a_failed_probe_stops_the_wait() {
    assert!(!wait_for_idle_depth(|| Err(()), Duration::from_secs(5)));
}
