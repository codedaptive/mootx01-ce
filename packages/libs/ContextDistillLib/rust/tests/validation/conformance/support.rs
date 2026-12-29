//! The per-bed shape conformance runner.

use crate::oracle_vectors;

use context_distill_lib::shape::classify_record;
use serde_json::Value;

/// Compare the port's ShapeDecision (serialised to Value) against the
/// oracle "shape" field from each JSONL row. All four beds, 509 rows.
pub(super) fn run_shape_conformance(bed: &str) {
    let rows = oracle_vectors::load_bed(bed);
    let mut failures = Vec::new();

    for (i, row) in rows.iter().enumerate() {
        let original = row["original"]
            .as_str()
            .unwrap_or_else(|| panic!("row {i} in {bed}: 'original' not a string"));

        let decision = classify_record(original);
        let got: Value = serde_json::to_value(&decision)
            .unwrap_or_else(|e| panic!("row {i} in {bed}: serialize failed: {e}"));

        let expected = row["shape"].clone();

        if got != expected {
            failures.push(format!(
                "row {i} primary={} labels={:?}\n  got      = {}\n  expected = {}",
                decision.primary,
                decision.labels,
                serde_json::to_string_pretty(&got).unwrap_or_default(),
                serde_json::to_string_pretty(&expected).unwrap_or_default(),
            ));
        }
    }

    if !failures.is_empty() {
        panic!(
            "{} / {} rows failed in bed '{}':\n{}",
            failures.len(),
            rows.len(),
            bed,
            failures.join("\n---\n")
        );
    }
}
