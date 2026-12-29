// query_date_window/window_contains.rs
//
// The `window_contains` function.

use super::QueryDateWindow;

/// True when an ISO event-time string falls inside the window (inclusive).
/// Lexicographic comparison is correct for the fixed-width UTC ISO shape.
pub fn window_contains(window: &QueryDateWindow, event_time: &str) -> bool {
    event_time >= window.start.as_str() && event_time <= window.end.as_str()
}
