use super::window;

/// The current call's window in the plain shape the memory-list snapshot
/// provider takes (plain integers and strings, no crate types): inclusive
/// epoch-millisecond bounds, or the argument name and message of a malformed
/// bound.
pub(crate) fn provider_window() -> Result<Option<(Option<i64>, Option<i64>)>, (&'static str, String)> {
    window()
        .map(|w| w.map(|w| (w.start_millis, w.end_millis)))
        .map_err(|e| (e.path, e.message))
}
