// query_date_window/padded_window.rs
//
// The `padded_window` function.

use super::{QueryDateWindow, shift_iso_day};

/// Returns the window widened by `days` on each side (the sliding-window
/// expansion: expand ±1 day at a time until enough candidates exist to
/// compare, hard cap ±10). Pure civil-calendar arithmetic; time-of-day
/// suffixes are preserved. `days <= 0` returns the window unchanged.
pub fn padded_window(window: &QueryDateWindow, days: i64) -> QueryDateWindow {
    if days <= 0 {
        return window.clone();
    }
    QueryDateWindow {
        start: shift_iso_day(&window.start, -days),
        end: shift_iso_day(&window.end, days),
        matched_text: window.matched_text.clone(),
    }
}
