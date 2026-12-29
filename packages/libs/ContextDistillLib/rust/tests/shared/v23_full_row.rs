//! The full-row v23.2 conformance runner shared by the unit and validation programs; each
//! includes it by `#[path]` from its v23_attributed_conformance/support.rs.

use context_distill_lib::complete_content::ReferenceExpansionLimits;
use context_distill_lib::converter::ContextDistillConverter;
use context_distill_lib::distiller::ContextDistiller;
use context_distill_lib::input::DistillationInput;
use serde_json::Value;

use crate::oracle_vectors;

/// Fields excluded from full-row conformance comparison.
/// These are record-identity or input fields, not converter output.
const EXCLUDED_KEYS: &[&str] = &[
    "drawer_id",
    "event_time",
    "original",
    "candidate",
    "enrichment_trailer",
];

/// Strip excluded keys and recursively sort all map keys for canonical comparison.
fn canonical_filtered(value: Value) -> Value {
    match value {
        Value::Object(map) => {
            let sorted: std::collections::BTreeMap<String, Value> = map
                .into_iter()
                .filter(|(k, _)| !EXCLUDED_KEYS.contains(&k.as_str()))
                .map(|(k, v)| (k, canonical_filtered(v)))
                .collect();
            Value::Object(sorted.into_iter().collect())
        }
        Value::Array(arr) => Value::Array(arr.into_iter().map(canonical_filtered).collect()),
        other => other,
    }
}

/// Run full-row conformance for one v23.2 bed.
///
/// Loads `{bed}-intent-span-v23-attributed.jsonl` from the in-tree Vectors
/// directory, distils every row with `IntentSpanV23Attributed`, and compares
/// the output (excluding identity/input keys, canonical key order) against the
/// oracle row.  Fails with a structured diagnostic if any row diverges.
pub(crate) fn run_v23_full_row_conformance(bed: &str) {
    let rows = oracle_vectors::load_bed_suffix(bed, "intent-span-v23-attributed");
    let distiller = ContextDistiller::new(ReferenceExpansionLimits::new(8_388_608, 64));
    let mut failures = Vec::new();
    let mut pass_count = 0usize;

    for (i, row) in rows.iter().enumerate() {
        let original = row["original"]
            .as_str()
            .unwrap_or_else(|| panic!("row {i} in {bed}: 'original' not a string"));
        let trailer = row["enrichment_trailer"].as_str().unwrap_or("");
        let drawer_id = row["drawer_id"].as_str().unwrap_or("?");

        let input = DistillationInput::new(original, trailer);
        let result = distiller.distill(&input, ContextDistillConverter::IntentSpanV23Attributed);

        let port_value: Value = serde_json::to_value(&result)
            .unwrap_or_else(|e| panic!("row {i}: serialise port failed: {e}"));

        let port_sorted   = canonical_filtered(port_value);
        let oracle_sorted = canonical_filtered(row.clone());

        let port_str   = serde_json::to_string(&port_sorted).unwrap_or_default();
        let oracle_str = serde_json::to_string(&oracle_sorted).unwrap_or_default();

        if port_str == oracle_str {
            pass_count += 1;
        } else {
            let first_diff = port_sorted.as_object()
                .and_then(|pm| oracle_sorted.as_object().map(|om| (pm, om)))
                .and_then(|(pm, om)| {
                    let all_keys: std::collections::BTreeSet<&str> =
                        pm.keys().chain(om.keys()).map(String::as_str).collect();
                    all_keys.into_iter().find(|k| pm.get(*k) != om.get(*k))
                        .map(|k| k.to_string())
                });
            failures.push(format!(
                "row {i} drawer={drawer_id} first_diff={first_diff:?}\n  port:   {port_str}\n  oracle: {oracle_str}",
            ));
        }
    }

    if !failures.is_empty() {
        panic!(
            "{} / {} rows failed in v23.2 bed '{}':\n{}",
            failures.len(),
            rows.len(),
            bed,
            failures.join("\n---\n"),
        );
    }
    assert_eq!(pass_count, rows.len(), "pass count mismatch in v23.2 bed '{bed}'");
}
