// query_date_window/query_date_parse.rs
//
// The `QueryDateParse` enum.

use super::QueryDateWindow;

/// The result of parsing a query for absolute date expressions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QueryDateParse {
    /// No absolute date expression found.
    None,
    /// Fully-anchored windows (year known).
    Anchored(Vec<QueryDateWindow>),
    /// Month-only expression: month known, year not — the recipe expands
    /// this against the estate's own year span.
    MonthOnly { month: u32, matched_text: String },
}
