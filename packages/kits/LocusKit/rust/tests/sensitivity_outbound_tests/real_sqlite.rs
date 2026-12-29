// codechi:test rit
//! The outbound filter over the real SQLite backend's own observer.

use std::collections::BTreeMap;
use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::sensitivity_filtered_storage::SensitivityFilteredStorage;
use persistence_kit::schema::ColumnDeclaration;
use persistence_kit::*;
use uuid::Uuid;

use super::support::*;

// MARK: - Real SQLite paths

#[test]
fn a_local_upsert_of_an_above_ceiling_row_reaches_the_filtered_stream_as_a_tombstone_only() {
    let p = sqlite_probe(six_tables());
    let ceiling = SensitivityFilteredStorage::new(p.base.clone(), AdjectiveSensitivity::Elevated, crate::support::fixed_clock::fixed_clock());
    let output = ceiling.observer().observe("drawers", every_event()).expect("observe");
    let (above, at) = (Uuid::new_v4(), Uuid::new_v4());
    let id = ["id".to_string()];
    ceiling.row_store().upsert("drawers", row(above, Some(RESTRICTED)), &id).expect("a local write is not refused");
    ceiling.row_store().upsert("drawers", row(at, Some(ELEVATED)), &id).expect("upsert");
    assert_tombstone(&next(&output, "the restricted upsert"), "drawers", above, "the restricted upsert");
    let passed = next(&output, "the elevated upsert");
    assert_eq!((passed.event, passed.row_key), (StorageEvent::Update, Some(at)), "the elevated upsert passes as itself");
    assert_eq!(passed.values, Some(row(at, Some(ELEVATED))), "the elevated upsert keeps its values");
    quiet(&output, "nothing else reaches the stream");
    assert_eq!(p.base.row_store().count("drawers", None), Ok(2), "both rows are stored locally");
}

#[test]
fn a_sqlite_update_that_raises_a_row_above_the_ceiling_emits_a_tombstone() {
    // `id` is declared UUID here, as in the Swift twin.
    let p = sqlite_probe(six_tables_with_id(ColumnDeclaration::uuid("id")));
    let (raised, touched) = (Uuid::new_v4(), Uuid::new_v4());
    store(&p.base, "drawers", raised, Some(ELEVATED));
    store(&p.base, "drawers", touched, Some(ELEVATED));
    let ceiling = SensitivityFilteredStorage::new(p.base.clone(), AdjectiveSensitivity::Elevated, crate::support::fixed_clock::fixed_clock());
    let output = ceiling.observer().observe("drawers", events(&[StorageEvent::Update])).expect("observe");
    let by_id = |key: Uuid| StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(key.to_string()));
    let rows = ceiling.row_store();
    assert_eq!(rows.update("drawers", BTreeMap::from([("adjectiveBitmap".to_string(), TypedValue::Bitmap(RESTRICTED))]), &by_id(raised)),
               Ok(1), "raised to restricted");
    assert_eq!(rows.update("drawers", BTreeMap::from([("operationalBitmap".to_string(), TypedValue::Bitmap(1))]), &by_id(touched)),
               Ok(1), "an elevated row touched");
    assert_tombstone(&next(&output, "the raised row"), "drawers", raised, "the raised row");
    let passed = next(&output, "the touched row");
    assert_eq!((passed.event, passed.row_key), (StorageEvent::Update, Some(touched)), "the touched row's update passes");
    assert_eq!(passed.values, Some(BTreeMap::from([
        ("id".to_string(), TypedValue::Uuid(touched)),
        ("adjectiveBitmap".to_string(), TypedValue::Bitmap(ELEVATED)),
        ("operationalBitmap".to_string(), TypedValue::Bitmap(1)),
    ])), "the touched row's update passes with its content");
    quiet(&output, "nothing else reaches the stream");
}

#[test]
fn a_tier_rise_tombstone_reflected_back_as_delete_sync_deletes_nothing() {
    let p = sqlite_probe(six_tables());
    let key = Uuid::new_v4();
    store(&p.base, "drawers", key, Some(RESTRICTED));
    let ceiling = SensitivityFilteredStorage::new(p.base.clone(), AdjectiveSensitivity::Secret, crate::support::fixed_clock::fixed_clock());
    let output = ceiling.observer().observe("drawers", events(&[StorageEvent::Delete])).expect("observe");
    assert_eq!(ceiling.retract_and_lower_ceiling(AdjectiveSensitivity::Elevated, &["drawers"]), Ok(()), "retracted");
    let tombstone = next(&output, "the retraction");
    assert_tombstone(&tombstone, "drawers", key, "the retraction");
    let reflected = tombstone.row_key.expect("row key");
    // The engine's tombstone predicate: the UUID and both text spellings.
    let predicate = StoragePredicate::In(Column::new("drawers", "id"), vec![TypedValue::Uuid(reflected),
        TypedValue::Text(reflected.to_string()), TypedValue::Text(reflected.to_string().to_uppercase())]);
    assert_eq!(ceiling.row_store().delete_sync("drawers", &predicate), Ok(0), "the reflected tombstone deletes nothing");
    assert_eq!(p.base.row_store().count("drawers", Some(&predicate)), Ok(1), "the local row stays");
}
