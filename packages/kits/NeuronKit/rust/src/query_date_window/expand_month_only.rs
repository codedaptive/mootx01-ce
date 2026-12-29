// query_date_window/expand_month_only.rs
//
// The `expand_month_only` function.

use super::QueryDateWindow;
use super::month_window::month_window;

/// Expands a month-only parse against a year range: one month window per
/// year, ascending.
pub fn expand_month_only(
    month: u32, matched_text: &str, years: std::ops::RangeInclusive<i32>,
) -> Vec<QueryDateWindow> {
    years.map(|y| month_window(y, month, matched_text)).collect()
}
