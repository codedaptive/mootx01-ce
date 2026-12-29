//! `render_distilled_recall`: the distilled recall surface, with its structured block builder.

use super::{control_lines, render_s1_row, structured_capabilities, structured_row_object, CandidateRowData, ComposedResult, ControlSignals};
use serde_json::Value;

/// Render the distilled recall surface: each row followed by its
/// distilled text as a four-space indented unlabeled continuation.
/// A row still owing a distillate (representation == "contentFallback")
/// receives the fallback marker then the verbatim content.
pub fn render_distilled_recall(rows: &[CandidateRowData], control: &ControlSignals) -> ComposedResult {
    let n = rows.len();
    let header = if n == 1 {
        "found 1 candidate memory, one per line".to_string()
    } else {
        format!("found {} candidate memories, one per line", n)
    };
    let mut lines = vec![header];
    for row in rows {
        lines.push(render_s1_row(row));
        if let Some(distilled_text) = &row.distilled {
            if row.representation.as_deref() == Some("contentFallback") {
                lines.push("    source: content (not yet distilled)".to_string());
                lines.push(format!("    {}", distilled_text));
            } else {
                // "distilled" or unknown — render as clean continuation.
                lines.push(format!("    {}", distilled_text));
            }
        }
    }
    lines.extend(control_lines(control));
    ComposedResult {
        text: lines.join("\n"),
        structured: Some(structured_s1(rows, control)),
    }
}

/// Build the structuredContent JSON for an S1 surface (base schema +
/// surface extensions + capabilities object).
fn structured_s1(rows: &[CandidateRowData], control: &ControlSignals) -> Value {
    let mut obj = serde_json::Map::new();
    obj.insert("results".to_string(), Value::Array(
        rows.iter().map(structured_row_object).collect()
    ));
    if let Some(caps) = structured_capabilities(control) {
        obj.insert("capabilities".to_string(), caps);
    }
    Value::Object(obj)
}
