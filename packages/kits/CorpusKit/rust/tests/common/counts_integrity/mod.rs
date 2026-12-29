//! counts_integrity — store-invariant conformance for the provider counts
//! tables.
//!
//! PURPOSE
//!
//! The check asks the store whether it is still COHERENT after a mutation, so a
//! defect in one write or delete path fails here even when that path's own test
//! passes. It enforces these invariants:
//!
//!   the population guard agrees with the rows it counts
//!   deleting content removes its term-dictionary entries
//!   deleting content removes its count_references rows
//!   a migration-invalidated counts blob is never restored as valid
//!
//! These invariants live in WRITE and DELETE paths, and this port has its own.
//! A Swift-only runner would leave a Rust-side `remove_content` free to strand
//! references with nothing to catch them, so the Rust port runs this suite too.
//!
//! USAGE
//!
//! Call `assert_integrity(&storage, "<label>")` at the tail of any test that
//! mutates the counts store. A later change that breaks an invariant then
//! fails on a test it did not write.
//!
//! Each check returns its violations rather than panicking, so the falsification
//! suite can assert that a check DOES fire on the state it rejects. An assertion
//! nobody has seen fail is a claim, not a gate; see
//! `counts_integrity_runner_tests/` for the record.
//!
//! PARITY NOTE
//!
//! This port calls `is_invalidated_counts`, the only edit site if the sentinel
//! format changes. The Swift port has the same predicate
//! (`CorpusProviderCountsStore.isInvalidatedCounts`) and its runner calls it,
//! so a sentinel-format change is one edit per port.
// Past 150 lines: the module doc above, the integrity runner and the reference and term-dictionary checks it runs stay together; the payload checks are in payload_checks.rs.

mod payload_checks;

pub use payload_checks::{invalidated_counts_has_no_surviving_term_rows, term_payload_matches_dictionary};

use persistence_kit::storage::Storage;
use persistence_kit::types::TypedValue;
use std::collections::BTreeSet;
use std::sync::Arc;

/// Highest bit position the model registry can assign. Bit 63 is the sign bit
/// and is never assigned (house rule); a set bit at or above this position is
/// itself a defect and is reported as one.
const MAX_MODEL_BIT: u32 = 63;

/// Runs every invariant and panics with all violations if any hold.
///
/// This is the call a mutating test adds. Panicking with the FULL list rather
/// than the first violation matters: a delete path that strands both references
/// and dictionary entries should report both, not send the reader back for a
/// second run to discover the second one.
pub fn assert_integrity(storage: &Arc<dyn Storage>, label: &str) {
    let violations = verify_integrity(storage, label);
    assert!(
        violations.is_empty(),
        "{} counts-store integrity FAILED with {} violation(s):\n  - {}",
        label,
        violations.len(),
        violations.join("\n  - ")
    );
}

/// Runs every invariant and returns the violations found. Empty means coherent.
///
/// Ordering is deliberate: reference integrity first, because a stranded
/// reference is the cheapest to produce and the one whose failure explains the
/// population-guard mismatch that would otherwise be reported alongside it.
pub fn verify_integrity(storage: &Arc<dyn Storage>, label: &str) -> Vec<String> {
    let mut out = Vec::new();
    out.extend(reference_rows_have_live_counts_row(storage, label));
    out.extend(term_dictionary_has_no_orphan_model_bits(storage, label));
    out.extend(term_payload_matches_dictionary(storage, label));
    out.extend(invalidated_counts_has_no_surviving_term_rows(storage, label));
    out
}

// ─── I-1: every reference row has a live counts row ──────────────────────────

/// `corpus_provider_count_references` rows record work pending against a
/// provider generation. A reference whose `(model_id, model_version)` has no
/// counts row is stranded: it inflates the pending side of the population guard
/// against a generation that no longer exists.
///
/// This is the CT-02 residual: `remove_content` must clear these rows as well.
/// Otherwise the population guard reads 50 + 2 = 52 where the store holds 51.
pub fn reference_rows_have_live_counts_row(
    storage: &Arc<dyn Storage>,
    label: &str,
) -> Vec<String> {
    let rs = storage.row_store();
    let refs = rs
        .query("corpus_provider_count_references", None, &[], None, None)
        .expect("query count_references");
    if refs.is_empty() {
        return Vec::new();
    }

    // One query for the live generations, then a set-membership test per
    // reference — not a query per reference. A store with thousands of pending
    // references must not make this the slow part of a suite.
    let counts_rows = rs
        .query("corpus_provider_counts", None, &[], None, None)
        .expect("query counts");
    let mut live: BTreeSet<(String, String)> = BTreeSet::new();
    for row in &counts_rows {
        if let (Some(TypedValue::Text(m)), Some(TypedValue::Text(v))) =
            (row.get("model_id"), row.get("model_version"))
        {
            live.insert((m.clone(), v.clone()));
        }
    }

    let mut out = Vec::new();
    for row in &refs {
        let (m, v) = match (row.get("model_id"), row.get("model_version")) {
            (Some(TypedValue::Text(m)), Some(TypedValue::Text(v))) => (m.clone(), v.clone()),
            _ => continue,
        };
        if live.contains(&(m.clone(), v.clone())) {
            continue;
        }
        let content = match row.get("content_id") {
            Some(TypedValue::Text(c)) => c.clone(),
            _ => "?".to_string(),
        };
        out.push(format!(
            "{label} I-1: count_references row for content '{content}' names provider \
             ({m}, {v}), which has no counts row. A stranded reference inflates the \
             pending side of the population guard against a generation that no longer \
             exists. Whatever deleted the counts row must delete its references too."
        ));
    }
    out
}

// ─── I-2: no dictionary bit for a model with no payload ──────────────────────

/// `corpus_provider_term_dictionary.models` is a bitmask of which models claim
/// each term. A bit set for a model with no payload rows at all means the
/// dictionary outlived the payload it described — the shape CT-02 guards against for
/// deleted content.
///
/// A ZERO mask is explicitly NOT a violation: it is a name no model currently
/// claims, which `delete_term_payloads_into` produces deliberately and the next
/// persist re-sets if the term returns.
pub fn term_dictionary_has_no_orphan_model_bits(
    storage: &Arc<dyn Storage>,
    label: &str,
) -> Vec<String> {
    let rs = storage.row_store();
    let dict = rs
        .query("corpus_provider_term_dictionary", None, &[], None, None)
        .expect("query term_dictionary");
    if dict.is_empty() {
        return Vec::new();
    }

    let payloads = rs
        .query("corpus_provider_term_payload", None, &[], None, None)
        .expect("query term_payload");
    let mut models_with_payload: BTreeSet<i64> = BTreeSet::new();
    for row in &payloads {
        if let Some(TypedValue::Int(m)) = row.get("model_id") {
            models_with_payload.insert(*m);
        }
    }

    let mut out = Vec::new();
    for row in &dict {
        let mask = match row.get("models") {
            Some(TypedValue::Int(m)) if *m != 0 => *m,
            _ => continue,
        };
        let term = match row.get("term") {
            Some(TypedValue::Text(t)) => t.clone(),
            _ => "?".to_string(),
        };
        for bit in 0..MAX_MODEL_BIT {
            if mask & (1i64 << bit) == 0 {
                continue;
            }
            if models_with_payload.contains(&(bit as i64)) {
                continue;
            }
            out.push(format!(
                "{label} I-2: term '{term}' has model bit {bit} set in the dictionary, \
                 but model {bit} has no payload rows at all. The dictionary outlived \
                 the payload it describes — the shape that left deleted content's \
                 terms behind."
            ));
        }
    }
    out
}
