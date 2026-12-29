//! Invariants I-3 and I-4 of the counts-integrity check: payload rows the
//! dictionary describes, and no v3 vocab rows behind an invalidated counts blob.

use corpus_kit::corpus_provider_counts_store::is_invalidated_counts;
use persistence_kit::predicate::StoragePredicate;
use persistence_kit::storage::Storage;
use persistence_kit::types::{Column, TypedValue};
use std::collections::BTreeMap;
use std::sync::Arc;

// ─── I-3: every payload row is described by the dictionary ───────────────────

/// The inverse of I-2, and the one that catches a payload written without its
/// dictionary entry. `(model_id, term_id)` in the payload table must name a
/// `term_id` the dictionary knows, with this model's bit set.
///
/// Without this, a payload row is unreachable: nothing maps a term string to
/// it, so it is resident bytes no query can return.
pub fn term_payload_matches_dictionary(storage: &Arc<dyn Storage>, label: &str) -> Vec<String> {
    let rs = storage.row_store();
    let payloads = rs
        .query("corpus_provider_term_payload", None, &[], None, None)
        .expect("query term_payload");
    if payloads.is_empty() {
        return Vec::new();
    }

    let dict = rs
        .query("corpus_provider_term_dictionary", None, &[], None, None)
        .expect("query term_dictionary");
    let mut mask_by_term: BTreeMap<i64, i64> = BTreeMap::new();
    for row in &dict {
        if let (Some(TypedValue::Int(t)), Some(TypedValue::Int(m))) =
            (row.get("term_id"), row.get("models"))
        {
            mask_by_term.insert(*t, *m);
        }
    }

    let mut out = Vec::new();
    for row in &payloads {
        let (model, term_id) = match (row.get("model_id"), row.get("term_id")) {
            (Some(TypedValue::Int(m)), Some(TypedValue::Int(t))) => (*m, *t),
            _ => continue,
        };
        match mask_by_term.get(&term_id) {
            None => out.push(format!(
                "{label} I-3: payload row (model {model}, term_id {term_id}) has no \
                 dictionary entry. Nothing maps a term string to this row, so it is \
                 bytes no query can reach."
            )),
            Some(mask) if mask & (1i64 << model) == 0 => out.push(format!(
                "{label} I-3: payload row (model {model}, term_id {term_id}) exists, but \
                 the dictionary does not set model {model}'s bit for that term. The \
                 payload is unreachable through the dictionary meant to describe it."
            )),
            Some(_) => {}
        }
    }
    out
}

// ─── I-4: an invalidated counts blob has no surviving v3 term rows ───────────

/// `mootx01 upgrade` invalidates a provider's counts by writing the empty-blob
/// sentinel, and Step 1 of that migration DELETEs every `corpus_provider_vocab`
/// row (upgrade.rs, "legacy vocab rows must be gone"). A generation carrying
/// the sentinel alongside surviving v3 vocab rows therefore contradicts the
/// migration's own contract: a restore would find those rows and use them,
/// which is what the sentinel exists to prevent.
///
/// Scope is the v3 `corpus_provider_vocab` table ONLY. Surviving v4 term rows
/// are legal and expected — the migration leaves them deliberately, pinned by
/// T2 of `corpus_counts_blob_sentinel_tests/sentinel_recovery.rs`. Widening this check to v4
/// would fail on a correctly migrated estate.
pub fn invalidated_counts_has_no_surviving_term_rows(
    storage: &Arc<dyn Storage>,
    label: &str,
) -> Vec<String> {
    let rs = storage.row_store();
    let counts_rows = rs
        .query("corpus_provider_counts", None, &[], None, None)
        .expect("query counts");

    let mut out = Vec::new();
    for row in &counts_rows {
        // The shared predicate, not an inline emptiness test: a future sentinel
        // format change stays a single-site edit in the store.
        match row.get("counts") {
            Some(TypedValue::Blob(b)) if is_invalidated_counts(b) => {}
            _ => continue,
        }
        let (m, v) = match (row.get("model_id"), row.get("model_version")) {
            (Some(TypedValue::Text(m)), Some(TypedValue::Text(v))) => (m.clone(), v.clone()),
            _ => continue,
        };

        let vocab_count = rs
            .count(
                "corpus_provider_vocab",
                Some(&StoragePredicate::And(vec![
                    StoragePredicate::Eq(
                        Column::new("corpus_provider_vocab", "model_id"),
                        TypedValue::Text(m.clone()),
                    ),
                    StoragePredicate::Eq(
                        Column::new("corpus_provider_vocab", "model_version"),
                        TypedValue::Text(v.clone()),
                    ),
                ])),
            )
            .expect("count vocab");
        if vocab_count > 0 {
            out.push(format!(
                "{label} I-4: provider ({m}, {v}) carries the migration invalidation \
                 sentinel but still has {vocab_count} v3 vocab row(s). The migration \
                 deletes every one of them; a restore would find these and use them, \
                 which is precisely what the sentinel exists to prevent."
            ));
        }
    }
    out
}
