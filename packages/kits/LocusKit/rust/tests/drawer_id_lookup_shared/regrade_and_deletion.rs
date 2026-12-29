// codechi:test rit
//! Regrade backfill and canonical deletion find the other spelling.

use std::collections::BTreeMap;

use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::fact_enumeration::FactCanonicalValueStore;
use locus_kit::fact_source_regrade::backfill_accepted;
use persistence_kit::types::TypedValue;
use substrate_types::RowState;

use super::support::{NOW, VECTOR_LOWER, VECTOR_UPPER, each_backend, lookup, plant_with, plant, kg_fact, rows, bits, tid};

// MARK: - 9. Regrade and canonical deletion

/// The regrade backfill finds an accepted fact's source stored in the other spelling and demotes
/// the fact the source's tier now requires.
#[test]
fn regrade_backfill_finds_other_spelling_source() {
    each_backend("regrade_backfill_finds_other_spelling_source", |backend| {
        let h = lookup(backend);
        plant_with(&h, VECTOR_UPPER, "note", AdjectiveSensitivity::Restricted, "001", None);
        let fact_id = tid("regrade-fact");
        let mut fact = kg_fact(&fact_id, VECTOR_LOWER);
        fact.adjective_bitmap = RowState::Accepted as i64;
        h.store.add_kg_fact(&fact).expect("add fact");
        let demoted = backfill_accepted(h.storage.as_ref(), NOW + 200_000).unwrap_or(0);
        assert_eq!(demoted, 1, "{backend:?}: the backfill finds the other-spelling source and demotes the fact");
        let after = rows(&h, "kg_facts", "id", &[fact_id.as_str()]);
        let state = bits(after.first().and_then(|row| row.get("adjectiveBitmap"))) & 63;
        assert_ne!(state, RowState::Accepted as i64, "{backend:?}: the fact is no longer accepted");
    });
}

/// Deleting a source's canonical values finds the facts stored with the other spelling of the source.
/// Rust's canonical deletion is `pub(crate)`, so the gate reaches it through the public expunge of
/// the source drawer, which runs the same deletion in both stores.
#[test]
fn delete_for_source_finds_other_spelling_fact_refs() {
    each_backend("delete_for_source_finds_other_spelling_fact_refs", |backend| {
        let h = lookup(backend);
        // The canonical-values table is a side schema, opened on its own as its tests do.
        h.storage.open(&FactCanonicalValueStore::schema_declaration()).expect("canonical side schema");
        plant(&h, VECTOR_UPPER);
        let fact_id = tid("canonical-fact");
        h.store.add_kg_fact(&kg_fact(&fact_id, VECTOR_LOWER)).expect("add fact");
        let canonical = BTreeMap::from([
            ("fact_id".to_string(), TypedValue::Text(fact_id.clone())),
            ("catalog_id".to_string(), TypedValue::Text("catalog".into())),
            ("shape_id".to_string(), TypedValue::Text("shape".into())),
            ("value_type".to_string(), TypedValue::Text("text".into())),
            ("normalized_value".to_string(), TypedValue::Text("value".into())),
            ("payload_version".to_string(), TypedValue::Int(1)),
            ("canonical_payload".to_string(), TypedValue::Json(b"{}".to_vec())),
        ]);
        h.storage.row_store().insert("kg_fact_canonical_values", canonical).expect("canonical row");
        let expunged = h.store.expunge_gated(VECTOR_UPPER, "test", None, NOW + 300_000, true,
                                             AdjectiveSensitivity::Secret, false);
        assert!(expunged.is_ok(), "{backend:?}: the source drawer's expunge succeeds");
        let left = rows(&h, "kg_fact_canonical_values", "fact_id", &[fact_id.as_str()]);
        assert!(left.is_empty(), "{backend:?}: the canonical values of the other-spelling source are deleted");
    });
}
