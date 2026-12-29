//! `render_federated_recall`: the per-estate federated recall surface.

use super::{control_lines, render_s1_row, structured_row_object, CandidateRowData, ComposedResult, FederatedSection};
use serde_json::{json, Value};

/// Render the federated recall surface: one section per estate with
/// `estate: <name> [<uuid>]` header before each S1 block.
pub fn render_federated_recall(estates: &[FederatedSection]) -> ComposedResult {
    let mut lines: Vec<String> = Vec::new();
    let mut all_rows: Vec<&CandidateRowData> = Vec::new();
    for section in estates {
        lines.push(format!("estate: {} [{}]", section.estate_name, section.estate_id));
        let n = section.rows.len();
        let h = if n == 1 {
            "found 1 candidate memory, one per line".to_string()
        } else {
            format!("found {} candidate memories, one per line", n)
        };
        lines.push(h);
        for row in &section.rows {
            lines.push(render_s1_row(row));
        }
        lines.extend(control_lines(&section.control));
        all_rows.extend(section.rows.iter());
    }
    // Structured: all rows combined (per §8.9, one entry per rendered row).
    ComposedResult {
        text: lines.join("\n"),
        structured: Some(json!({
            "results": Value::Array(all_rows.iter().map(|r| structured_row_object(r)).collect())
        })),
    }
}
