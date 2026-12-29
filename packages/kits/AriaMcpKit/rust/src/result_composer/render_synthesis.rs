//! `render_synthesis`: the grounded synthesis document.

use super::{control_lines, render_s1_row, structured_capabilities, structured_row_object, ComposedResult, SynthesisData};
use serde_json::{json, Value};

/// Render the grounded synthesis document.
/// When cue_terms is None, the `query:` line is omitted (whole-estate form).
/// No scaffold fields (no `summary:`, `patterns:`, etc. labels).
pub fn render_synthesis(data: &SynthesisData) -> ComposedResult {
    let drawer = if data.drawer_count == 1 { "drawer" } else { "drawers" };
    let mut lines = vec![format!("grounded_synthesis: {} {}", data.drawer_count, drawer)];
    if let Some(cues) = &data.cue_terms {
        lines.push(format!("query: {}", cues.join(", ")));
    }
    lines.push(data.summary.clone());
    // Candidate section: S1 sub-block (header + rows).
    let n = data.rows.len();
    let candidate_header = if n == 1 {
        "found 1 candidate memory, one per line".to_string()
    } else {
        format!("found {} candidate memories, one per line", n)
    };
    lines.push(candidate_header);
    for row in &data.rows {
        lines.push(render_s1_row(row));
    }
    lines.extend(control_lines(&data.control));

    // Structured: top-level cues + summary + results.
    let mut struct_obj = serde_json::Map::new();
    struct_obj.insert("results".to_string(), Value::Array(
        data.rows.iter().map(structured_row_object).collect()
    ));
    if let Some(cues) = &data.cue_terms {
        struct_obj.insert("cues".to_string(), Value::Array(
            cues.iter().map(|c| json!(c)).collect()
        ));
    }
    struct_obj.insert("summary".to_string(), json!(&data.summary));
    if let Some(caps) = structured_capabilities(&data.control) {
        struct_obj.insert("capabilities".to_string(), caps);
    }
    ComposedResult {
        text: lines.join("\n"),
        structured: Some(Value::Object(struct_obj)),
    }
}
