// query_date_window/day_window.rs
//
// The `day_window` function.

use super::QueryDateWindow;

pub(super) fn day_window(y: i32, m: u32, d: u32, text: &str) -> QueryDateWindow {
    QueryDateWindow {
        start: format!("{y:04}-{m:02}-{d:02}T00:00:00Z"),
        end: format!("{y:04}-{m:02}-{d:02}T23:59:59Z"),
        matched_text: text.to_string(),
    }
}
