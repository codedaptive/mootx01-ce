//! Session-window extraction from a filter chain.

use locus_kit::filter::Filter;

// MARK: - Temporal window extraction

/// Extract a (start, end) session window from the filter chain (millisecond i64).
///
/// Returns `None` when the filter chain contains no temporal bounds — the temporal
/// boost mechanism is inactive for this call. Only `CreatedAfter` and
/// `CreatedBefore` contribute; all other filter cases are ignored. The window is
/// half-open: [start, end) with `None` meaning "no bound" on either side.
pub fn extract_temporal_window(filter: &Filter) -> Option<(Option<i64>, Option<i64>)> {
    let mut start: Option<i64> = None;
    let mut end: Option<i64> = None;
    extract_bounds(filter, &mut start, &mut end);
    if start.is_none() && end.is_none() {
        return None;
    }
    Some((start, end))
}

/// Recursive helper that walks the filter tree collecting temporal bounds.
fn extract_bounds(filter: &Filter, start: &mut Option<i64>, end: &mut Option<i64>) {
    match filter {
        Filter::CreatedAfter(date_ms) => {
            // Take the latest lower bound when multiple CreatedAfter appear.
            *start = Some(match *start {
                Some(existing) if *date_ms <= existing => existing,
                _ => *date_ms,
            });
        }
        Filter::CreatedBefore(date_ms) => {
            // Take the earliest upper bound when multiple CreatedBefore appear.
            *end = Some(match *end {
                Some(existing) if *date_ms >= existing => existing,
                _ => *date_ms,
            });
        }
        Filter::All(children) => {
            for child in children {
                extract_bounds(child, start, end);
            }
        }
        Filter::Any(children) => {
            // In an OR chain, take the broadest window — the union of bounds.
            for child in children {
                extract_bounds(child, start, end);
            }
        }
        Filter::Not(_) => {
            // NOT inverts the meaning; skip temporal extraction inside NOT.
        }
        _ => {}
    }
}
