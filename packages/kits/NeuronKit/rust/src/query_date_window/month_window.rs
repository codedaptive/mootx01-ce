// query_date_window/month_window.rs
//
// The `month_window` function.

use super::QueryDateWindow;
use super::days_in::days_in;

pub(super) fn month_window(y: i32, m: u32, text: &str) -> QueryDateWindow {
    QueryDateWindow {
        start: format!("{y:04}-{m:02}-01T00:00:00Z"),
        end: format!("{y:04}-{m:02}-{:02}T23:59:59Z", days_in(m, y)),
        matched_text: text.to_string(),
    }
}
