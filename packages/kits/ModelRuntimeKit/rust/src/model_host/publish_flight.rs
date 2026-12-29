use super::{Flight, ModelHostError};

/// Sets the flight's outcome and wakes every joiner waiting on it.
pub(super) fn publish_flight<T>(flight: &Flight<T>, outcome: Result<T, ModelHostError>) {
    let (slot, published) = &**flight;
    *slot.lock().unwrap_or_else(|p| p.into_inner()) = Some(outcome);
    published.notify_all();
}
