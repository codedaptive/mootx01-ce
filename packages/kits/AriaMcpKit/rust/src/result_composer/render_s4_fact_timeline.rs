//! `render_s4_fact_timeline`: the S4 fact-timeline surface.

use super::{ComposedResult, FactTimelineRow, SEP};

/// Render the S4 fact-timeline surface: seven time-major columns.
///   filedAt · lifecycle · factID · subject · predicate · object · source|-
pub fn render_s4_fact_timeline(facts: &[FactTimelineRow]) -> ComposedResult {
    let n = facts.len();
    let header = format!("fact timeline: {} fact{} in filing order (active and retired)",
                         n, if n == 1 { "" } else { "s" });
    let mut lines = vec![header];
    for fact in facts {
        let source = fact.source_drawer_id.as_deref().unwrap_or("-");
        let row = [fact.filed_at.as_str(), &fact.lifecycle, &fact.fact_id,
                   &fact.subject, &fact.predicate, &fact.object, source].join(SEP);
        lines.push(row);
    }
    ComposedResult { text: lines.join("\n"), structured: None }
}
