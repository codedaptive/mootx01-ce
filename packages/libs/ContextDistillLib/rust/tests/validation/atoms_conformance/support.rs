//! The span key and the per-bed subset check the atoms conformance tests share.

use crate::oracle_vectors;

use context_distill_lib::atoms::{intent_atoms, IntentAtom};
use serde_json::Value;

// ---------------------------------------------------------------------------
// Helper: span key from IntentAtom (start, end, kind, speaker)
// ---------------------------------------------------------------------------

#[derive(Debug, PartialEq, Eq, Hash)]
struct SpanKey {
    start: usize,
    end: usize,
    kind: String,
    speaker: Option<String>,
}

impl SpanKey {
    fn from_atom(atom: &IntentAtom) -> Self {
        SpanKey {
            start: atom.start,
            end: atom.end,
            kind: atom.kind.clone(),
            speaker: atom.speaker.clone(),
        }
    }

    fn from_oracle_span(span: &Value) -> Self {
        SpanKey {
            start: span["start"].as_u64().expect("start") as usize,
            end: span["end"].as_u64().expect("end") as usize,
            kind: span["kind"].as_str().expect("kind").to_string(),
            speaker: match &span["speaker"] {
                Value::Null => None,
                Value::String(s) => Some(s.clone()),
                other => panic!("unexpected speaker type: {other}"),
            },
        }
    }
}

// ---------------------------------------------------------------------------
// Subset check across all 509 oracle rows
// ---------------------------------------------------------------------------

pub(super) fn run_subset_check(bed: &str) {
    let rows = oracle_vectors::load_bed(bed);
    let mut failures: Vec<String> = Vec::new();

    for (i, row) in rows.iter().enumerate() {
        let original = row["original"]
            .as_str()
            .unwrap_or_else(|| panic!("row {i} in {bed}: 'original' not a string"));

        // Compute atoms from the Rust port.
        let result = intent_atoms(original);
        let produced_keys: std::collections::HashSet<SpanKey> = result
            .atoms
            .iter()
            .map(SpanKey::from_atom)
            .collect();

        // Check every oracle selected_source_span against produced atoms.
        let spans = match row.get("selected_source_spans") {
            Some(Value::Array(arr)) => arr,
            _ => continue, // no spans field → skip
        };

        let mut row_failures: Vec<String> = Vec::new();
        for span in spans {
            let key = SpanKey::from_oracle_span(span);
            if !produced_keys.contains(&key) {
                row_failures.push(format!(
                    "    span not found: start={} end={} kind={} speaker={:?}",
                    key.start, key.end, key.kind, key.speaker,
                ));
            }
        }
        if !row_failures.is_empty() {
            failures.push(format!(
                "row {i} bed={bed} drawer={} mode={} produced={} oracle_spans={}\n{}",
                &row["drawer_id"].as_str().unwrap_or("?")[..8],
                result.mode,
                result.atoms.len(),
                spans.len(),
                row_failures.join("\n"),
            ));
        }
    }

    if !failures.is_empty() {
        panic!(
            "{} / {} rows failed subset check in bed '{}':\n{}",
            failures.len(),
            rows.len(),
            bed,
            failures.join("\n---\n"),
        );
    }
}
