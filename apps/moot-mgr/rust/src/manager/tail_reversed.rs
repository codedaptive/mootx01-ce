use observer_sink::EventRow;

/// Take the newest `limit` events (input is oldest-first) and reverse them so
/// the result is newest-first.
pub(super) fn tail_reversed(mut events: Vec<EventRow>, limit: usize) -> Vec<EventRow> {
    if events.len() > limit {
        events.drain(0..events.len() - limit);
    }
    events.reverse();
    events
}
