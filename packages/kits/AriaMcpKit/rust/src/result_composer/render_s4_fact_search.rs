//! `render_s4_fact_search`: the S4 fact-search surface.

use super::{normalize_value, ComposedResult, FactSearchRow, SEP};

/// Render the S4 fact-search surface: six fixed columns.
///   factID · subject · predicate · object · sourceDrawerUUID|-  · filedAt
pub fn render_s4_fact_search(facts: &[FactSearchRow]) -> ComposedResult {
    let n = facts.len();
    let header = if n == 1 {
        "found 1 fact, one per line".to_string()
    } else {
        format!("found {} facts, one per line", n)
    };
    let mut lines = vec![header];
    for fact in facts {
        let source = fact.source_drawer_id.as_deref().unwrap_or("-");
        // Normalize S4 fields so embedded newlines cannot split the row and
        // embedded separators cannot add ghost columns.
        let row = [normalize_value(&fact.fact_id),
                   normalize_value(&fact.subject),
                   normalize_value(&fact.predicate),
                   normalize_value(&fact.object),
                   normalize_value(source),
                   normalize_value(&fact.filed_at)].join(SEP);
        lines.push(row);
    }
    ComposedResult { text: lines.join("\n"), structured: None }
}
