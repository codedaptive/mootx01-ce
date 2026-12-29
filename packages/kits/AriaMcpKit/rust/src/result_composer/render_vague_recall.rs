//! `render_vague_recall`: the two-tier vague-recall surface, with its structured block builder.

use super::{control_lines, render_s1_row, structured_capabilities, structured_row_object, CandidateRowData, ComposedResult, ControlSignals};
use serde_json::Value;

/// Render the two-tier vague-recall surface:
///   "found N vague summaries|summary, one per line"  + summary rows
///   "found M hydrated originals|original, one per line" + original rows
/// Both headers use their own singular/plural form.
pub fn render_vague_recall(
    summaries: &[CandidateRowData],
    originals: &[CandidateRowData],
    control: &ControlSignals,
) -> ComposedResult {
    let ns = summaries.len();
    let no = originals.len();
    let sum_header = if ns == 1 {
        "found 1 vague summary, one per line".to_string()
    } else {
        format!("found {} vague summaries, one per line", ns)
    };
    let orig_header = if no == 1 {
        "found 1 hydrated original, one per line".to_string()
    } else {
        format!("found {} hydrated originals, one per line", no)
    };
    let mut lines = vec![sum_header];
    for row in summaries {
        lines.push(render_s1_row(row));
    }
    lines.push(orig_header);
    for row in originals {
        lines.push(render_s1_row(row));
    }
    lines.extend(control_lines(control));
    let all_rows: Vec<&CandidateRowData> = summaries.iter().chain(originals.iter()).collect();
    ComposedResult {
        text: lines.join("\n"),
        structured: Some(structured_s1_ref(&all_rows, control)),
    }
}

/// Build the structuredContent JSON for an S1 surface from a reference slice.
fn structured_s1_ref(rows: &[&CandidateRowData], control: &ControlSignals) -> Value {
    let mut obj = serde_json::Map::new();
    obj.insert("results".to_string(), Value::Array(
        rows.iter().map(|r| structured_row_object(r)).collect()
    ));
    if let Some(caps) = structured_capabilities(control) {
        obj.insert("capabilities".to_string(), caps);
    }
    Value::Object(obj)
}
