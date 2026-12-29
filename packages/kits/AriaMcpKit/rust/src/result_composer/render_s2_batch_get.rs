//! `render_s2_batch_get`: the S2 batch-get surface.

use super::{render_s2_row, BatchGetEntry, ComposedResult};

/// Render the S2 batch-get surface (request order, exactly one line per
/// requested id in position; duplicates duplicate; not-found lines in place).
pub fn render_s2_batch_get(
    entries: &[BatchGetEntry],
    resolved: usize,
    requested: usize,
) -> ComposedResult {
    let header = format!("resolved {} of {} requested memories, in request order", resolved, requested);
    let mut lines = vec![header];
    for entry in entries {
        match entry {
            BatchGetEntry::Found(row) => lines.push(render_s2_row(row)),
            BatchGetEntry::NotFound(id) => lines.push(format!("not found: {}", id)),
        }
    }
    ComposedResult { text: lines.join("\n"), structured: None }
}
