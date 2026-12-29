// codechi:test rit
//! Rust twins of `SensitivityRetractionIDTests`: text ids are retracted under their UUID.

use std::collections::BTreeMap;
use std::collections::HashSet;
use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::sensitivity_filtered_storage::SensitivityFilteredStorage;
use persistence_kit::row_key_derivation::deterministic_row_key;
use persistence_kit::schema::ColumnDeclaration;
use persistence_kit::schema::TableDeclaration;
use persistence_kit::*;
use uuid::Uuid;

use super::support::*;

// MARK: - Twins of SensitivityRetractionIDTests

const PROBE_TABLE: &str = "retraction_probe";

fn retraction_probe() -> Probe {
    sqlite_probe(vec![TableDeclaration::new(PROBE_TABLE,
        vec![ColumnDeclaration::text("id"), ColumnDeclaration::int("adjectiveBitmap")], vec!["id".to_string()])])
}

/// Store each id at restricted, retract under elevated from secret, and read
/// the keys of the tombstones held for the first drawers subscription.
fn retracted_keys(ids: &[&str]) -> (HashSet<Uuid>, AdjectiveSensitivity) {
    let p = retraction_probe();
    for id in ids {
        p.base.row_store().insert(PROBE_TABLE, BTreeMap::from([
            ("id".to_string(), TypedValue::Text(id.to_string())), ("adjectiveBitmap".to_string(), TypedValue::Int(RESTRICTED)),
        ])).expect("store");
    }
    let ceiling = SensitivityFilteredStorage::new(p.base.clone(), AdjectiveSensitivity::Secret, crate::support::fixed_clock::fixed_clock());
    assert_eq!(ceiling.retract_and_lower_ceiling(AdjectiveSensitivity::Elevated, &[PROBE_TABLE]), Ok(()), "retracted");
    let output = ceiling.observer().observe("drawers", events(&[StorageEvent::Delete])).expect("observe");
    let keys = ids.iter().map(|id| {
        let change = next(&output, id);
        assert_eq!((change.event, change.table.as_str()), (StorageEvent::Delete, PROBE_TABLE), "{id}: a delete on the probe table");
        change.row_key.expect("row key")
    }).collect();
    (keys, ceiling.sync_ceiling())
}

#[test]
fn a_text_id_in_either_case_is_retracted_under_its_uuid() {
    let swift_written = Uuid::parse_str("0A1B2C3D-4E5F-4A6B-8C7D-9E0F1A2B3C4D").expect("uuid");
    let rust_written = Uuid::parse_str("1a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d").expect("uuid");
    let (keys, lowered) = retracted_keys(&[swift_written.to_string().to_uppercase().as_str(), rust_written.to_string().as_str()]);
    assert_eq!(keys, HashSet::from([swift_written, rust_written]), "each text id is retracted under its UUID");
    assert_eq!(lowered, AdjectiveSensitivity::Elevated, "the ceiling is lowered");
}

#[test]
fn a_non_uuid_id_is_retracted_and_does_not_stop_the_rest() {
    let uuid = Uuid::parse_str("2A1B2C3D-4E5F-4A6B-8C7D-9E0F1A2B3C4D").expect("uuid");
    // The non-UUID row is written first, so the scan reaches it first.
    let (keys, _) = retracted_keys(&["a-not-a-uuid", uuid.to_string().to_uppercase().as_str()]);
    assert_eq!(keys, HashSet::from([uuid, deterministic_row_key("a-not-a-uuid")]), "both rows are retracted");
}
