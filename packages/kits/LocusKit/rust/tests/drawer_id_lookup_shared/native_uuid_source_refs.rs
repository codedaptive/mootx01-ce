// codechi:test rit
//! Source refs on a native UUID store: regrade and canonical deletion.

use std::collections::BTreeMap;

use locus_kit::adjectives::{AdjectiveSensitivity, Trust};
use locus_kit::fact_enumeration::FactCanonicalValueStore;
use locus_kit::fact_source_regrade::backfill_accepted;
use persistence_kit::types::TypedValue;
use substrate_types::RowState;

use super::support::{NOW, VECTOR_UPPER, Backend, lookup, plant_with, plant, kg_fact, rows, set_column, bits, tid, Checks, native};

/// A regrade backfill demotes an accepted fact whose source reference is a native UUID value, as it demotes
/// the same fact with a TEXT source. InMemory only. The TEXT-sourced fact is the control: it shows the
/// fixture demotes, so a native fact that stays accepted is the native reference that was not read.
#[test]
fn native_uuid_source_refs_regrade() {
    let mut checks = Checks::default();
    let h = lookup(Backend::InMemory);
    plant_with(&h, VECTOR_UPPER, "note", AdjectiveSensitivity::Restricted, "001", None);
    // Canonical fact trust meets S-1; matching source trust isolates the sensitivity tightening.
    // The source is restricted and each fact is normal, so the backfill demotes both facts.
    let source_bits = bits(rows(&h, "drawers", "id", &[VECTOR_UPPER]).first().and_then(|row| row.get("adjectiveBitmap")))
        | ((Trust::Canonical as i64) << 18);
    set_column(&h, "drawers", "id", VECTOR_UPPER, "adjectiveBitmap", TypedValue::Bitmap(source_bits));
    let text_fact = tid("regrade-text-control");
    let native_fact = tid("regrade-native-ref");
    for fact_id in [&text_fact, &native_fact] {
        let mut fact = kg_fact(fact_id, VECTOR_UPPER);
        fact.adjective_bitmap = ((Trust::Canonical as i64) << 18) | RowState::Accepted as i64;
        h.store.add_kg_fact(&fact).expect("add fact");
    }
    set_column(&h, "kg_facts", "id", &native_fact, "sourceDrawerID", native(VECTOR_UPPER));
    let demoted = backfill_accepted(h.storage.as_ref(), NOW + 200_000).unwrap_or(0);
    let state = |fact_id: &str| bits(rows(&h, "kg_facts", "id", &[fact_id]).first().and_then(|row| row.get("adjectiveBitmap"))) & 63;
    checks.check(state(&text_fact) != RowState::Accepted as i64, "control: the TEXT-sourced fact is demoted".into());
    checks.check(state(&native_fact) != RowState::Accepted as i64, "the native-UUID-sourced fact is demoted".into());
    checks.check(demoted == 2, format!("the backfill demotes both facts, reports {demoted}"));
    checks.finish("native_uuid_source_refs_regrade");
}

/// Expunging a drawer deletes the canonical values of the fixture fact whose source reference is a
/// native UUID value. InMemory only: the source reference matches through its uppercase comparison text.
#[test]
fn native_uuid_source_refs_delete_canonical_values() {
    let mut checks = Checks::default();
    let h = lookup(Backend::InMemory);
    h.storage.open(&FactCanonicalValueStore::schema_declaration()).expect("canonical side schema");
    plant(&h, VECTOR_UPPER);
    let fact_id = tid("native-canonical-fact");
    h.store.add_kg_fact(&kg_fact(&fact_id, VECTOR_UPPER)).expect("add fact");
    set_column(&h, "kg_facts", "id", &fact_id, "sourceDrawerID", native(VECTOR_UPPER));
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
    checks.check(expunged.is_ok(), "the source drawer's expunge succeeds".into());
    checks.check(rows(&h, "kg_fact_canonical_values", "fact_id", &[fact_id.as_str()]).is_empty(),
                 "the canonical values of the native-UUID source are deleted".into());
    checks.finish("native_uuid_source_refs_delete_canonical_values");
}
