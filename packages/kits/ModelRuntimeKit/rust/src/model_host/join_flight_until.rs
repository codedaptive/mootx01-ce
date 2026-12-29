use std::time::Instant;
use super::Flight;

/// Waits until the flight's leader publishes or `until` passes, whichever is first
/// (no `until`: until it publishes); true when it published. Like `join_flight`,
/// the wait holds only the flight's lock.
pub(super) fn join_flight_until<T>(flight: &Flight<T>, until: Option<Instant>) -> bool {
    let (slot, published) = &**flight;
    let mut guard = slot.lock().unwrap_or_else(|p| p.into_inner());
    loop {
        if guard.is_some() { return true; }
        guard = match until {
            None => published.wait(guard).unwrap_or_else(|p| p.into_inner()),
            Some(until) => {
                let left = until.saturating_duration_since(Instant::now());
                if left.is_zero() { return false; }
                published.wait_timeout(guard, left).unwrap_or_else(|p| p.into_inner()).0
            }
        };
    }
}
