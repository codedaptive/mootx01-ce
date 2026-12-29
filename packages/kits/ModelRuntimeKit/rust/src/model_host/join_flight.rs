use super::{Flight, ModelHostError};

/// Waits until the flight's leader publishes, then returns its outcome. The wait
/// holds only the flight's own lock, never the host's.
pub(super) fn join_flight<T: Clone>(flight: &Flight<T>) -> Result<T, ModelHostError> {
    let (slot, published) = &**flight;
    let mut guard = slot.lock().unwrap_or_else(|p| p.into_inner());
    loop {
        if let Some(outcome) = &*guard { return outcome.clone(); }
        guard = published.wait(guard).unwrap_or_else(|p| p.into_inner());
    }
}
