use serde_json::{Map, Value};

use super::json_fields::{integer, object, sent};
use super::{V2DataMobilityConfirmation, V2WriteConfirmation};

impl V2DataMobilityConfirmation {
    /// `moot_reclassify_fdc`: the versions, counts, floor stamp and change list
    /// the server computed. `applied` repeats the call's `apply`, `estate_id`
    /// is launch context, and `mode` stays only when the call omitted it (the
    /// server's default). The text is the report's lines without an estate
    /// line or the call's limit, and names the mode only when the server chose
    /// it: the `mode:` line and the `note:` line's `mode=<mode>` appear only
    /// when the call omitted `mode`. The learned scorer (`mode: scorer`, always
    /// sent) has a one-line text. On a scorer apply each `changes` row keeps
    /// `id` (the join key) and drops `result_id` and `source_revision_digest`,
    /// which repeat the call's selections; a dry run keeps both, since the
    /// caller needs them to apply.
    pub fn reclassify(arguments: &Value, server: &Value) -> V2WriteConfirmation {
        let report = object(server);
        let mode_omitted = !sent(arguments, "mode");
        let scorer = report.get("mode").and_then(Value::as_str) == Some("scorer");
        let mut data = report.clone();
        data.retain(|key, _| !(key == "applied" || key == "estate_id" || (key == "mode" && !mode_omitted)));
        if let (true, Some(Value::Bool(true)), Some(Value::Array(changes))) = (scorer, arguments.get("apply"), data.get_mut("changes")) {
            for row in changes.iter_mut() {
                let mut kept = object(row);
                kept.retain(|key, _| key != "result_id" && key != "source_revision_digest");
                *row = Value::Object(kept);
            }
        }
        if scorer {
            let text = format!(
                "Learned FDC suggestions: {}; applied: {}.",
                integer(&report, "candidates"), integer(&report, "updated"));
            return V2WriteConfirmation::new(data, text);
        }
        V2WriteConfirmation::new(data, reclassify_lines(&report, mode_omitted).join("\n"))
    }
}

fn reclassify_lines(report: &Map<String, Value>, mode_omitted: bool) -> Vec<String> {
    let applied = report.get("applied") == Some(&Value::Bool(true));
    let mode = report.get("mode").and_then(Value::as_str).unwrap_or("");
    let skipped = integer(report, "skipped_non_candidate_changes");
    let text = |key| report.get(key).and_then(Value::as_str).unwrap_or("none");
    let count = |key| integer(report, key);
    let mut lines = vec!["fdc_reclassify complete.".to_owned()];
    if mode_omitted {
        lines.push(format!("mode: {mode}"));
    }
    lines.extend([
        format!("fdc_data_version: {}", text("fdc_data_version")),
        format!("fdc_recalculation_version: {}", text("fdc_recalculation_version")),
        format!("estate_recalced_data_version_before: {}", text("estate_recalced_data_version_before")),
        format!("scanned: {} active drawer(s)", count("scanned")),
        format!("unchanged: {}", count("unchanged")),
        format!("empty_content: {}", count("empty_content")),
        format!("candidates: {}", count("candidates")),
        if applied { format!("updated: {}", count("updated")) } else { format!("would_update: {}", count("would_update")) },
        format!("unclassified_after: {}", count("unclassified_after")),
        format!("skipped_non_candidate_changes: {skipped}"),
        format!("estate_recalced_data_version_after: {}", text("estate_recalced_data_version_after")),
        format!("floor_stamp: {}", text("floor_stamp")),
    ]);
    if !applied {
        lines.push("dry_run: pass apply=true to write candidate anchor changes".to_owned());
    }
    if mode != "all" && skipped > 0 {
        let left = if mode_omitted {
            format!("mode={mode} left {skipped} changed non-suspect anchor(s) untouched")
        } else {
            format!("{skipped} changed non-suspect anchor(s) left untouched")
        };
        lines.push(format!("note: {left}; rerun with mode=all to reset every changed active drawer from content"));
    }
    lines.extend(change_lines(report));
    lines
}

/// The listed changes, one per line, and how many more there are.
fn change_lines(report: &Map<String, Value>) -> Vec<String> {
    let changes: Vec<&Map<String, Value>> = report.get("changes").and_then(Value::as_array)
        .map(|rows| rows.iter().filter_map(Value::as_object).collect()).unwrap_or_default();
    if changes.is_empty() {
        return Vec::new();
    }
    let omitted = integer(report, "changes_omitted");
    let mut lines = vec!["changes:".to_owned()];
    lines.extend(changes.iter().map(|change| format!(
        "  {}: {} -> {}",
        change.get("id").and_then(Value::as_str).unwrap_or(""), anchor(change, "old"), anchor(change, "new"))));
    if omitted > 0 {
        lines.push(format!("  ... {omitted} more"));
    }
    lines
}

/// `code [qid]`, or the code alone when the change names no QID.
fn anchor(change: &Map<String, Value>, side: &str) -> String {
    let code = change.get(&format!("{side}_code")).and_then(Value::as_str).unwrap_or("");
    match change.get(&format!("{side}_qid")).and_then(Value::as_str) {
        Some(qid) => format!("{code} [{qid}]"),
        None => code.to_owned(),
    }
}
