//! `render_s2_listing`: the S2 memory-list surface.

use super::{render_s2_row, CandidateRowData, ComposedResult};

/// Render the S2 memory-list surface (filing order, unranked).
pub fn render_s2_listing(wing: &str, room: &str, rows: &[CandidateRowData]) -> ComposedResult {
    let n = rows.len();
    let header = format!("listing {} memories in {} / {} — filing order, unranked", n, wing, room);
    let mut lines = vec![header];
    for row in rows {
        lines.push(render_s2_row(row));
    }
    ComposedResult { text: lines.join("\n"), structured: None }
}
