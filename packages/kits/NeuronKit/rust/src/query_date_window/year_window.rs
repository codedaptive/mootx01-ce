// query_date_window/year_window.rs
//
// The `year_window` function.

use super::QueryDateWindow;

pub(super) fn year_window(y: i32, text: &str) -> QueryDateWindow {
    QueryDateWindow {
        start: format!("{y:04}-01-01T00:00:00Z"),
        end: format!("{y:04}-12-31T23:59:59Z"),
        matched_text: text.to_string(),
    }
}
