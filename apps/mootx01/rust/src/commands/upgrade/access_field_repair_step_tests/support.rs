use super::*;

pub(super) const FACT: &str = "00000000-0000-4000-8000-0000000fe001";
pub(super) const TUNNEL: &str = "access-repair-tunnel";
pub(super) const I22_FACT: &str = "00000000-0000-4000-8000-0000000fe002";
pub(super) const ACCEPTED_FACT: &str = "00000000-0000-4000-8000-0000000fe003";

pub(super) const ACCEPTED_UNDECLARED: i64 = substrate_types::RowState::Accepted as i64 | 17 << 6 | 6 << 18;

pub(super) fn sqlite(path: &std::path::Path) -> persistence_kit::sqlite::SqliteStorage {
    persistence_kit::sqlite::SqliteStorage::new(EstateConfiguration::new(
        uuid::Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: path.display().to_string(), busy_timeout_secs: 5.0 },
    )).unwrap()
}

pub(super) fn stored(path: &std::path::Path, table: &str, id: &str) -> i64 {
    let storage = sqlite(path);
    locus_kit::schema::open_current(&storage, false).unwrap();
    let rows = storage.row_store().query(table,
        Some(&StoragePredicate::Eq(Column::new(table, "id"), TypedValue::Text(id.into()))), &[], Some(1), None).unwrap();
    let _ = storage.close();
    match rows.first().and_then(|row| row.get("adjectiveBitmap")) {
        Some(TypedValue::Bitmap(value)) | Some(TypedValue::Int(value)) => *value,
        _ => -1,
    }
}

/// Drawer `id`'s stored `content_fingerprint` bytes, read raw (the row
/// need not decode).
pub(super) fn stored_print(path: &std::path::Path, id: &str) -> Option<Vec<u8>> {
    let storage = sqlite(path);
    locus_kit::schema::open_current(&storage, false).unwrap();
    let rows = storage.row_store().query("drawers",
        Some(&StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(id.into()))), &[], Some(1), None).unwrap();
    let _ = storage.close();
    match rows.first().and_then(|row| row.get("content_fingerprint")) {
        Some(TypedValue::Blob(bytes)) => Some(bytes.clone()),
        _ => None,
    }
}

/// The `repairAccessField` events recorded for row `id`: each event's
/// before adjective bitmap, actor and reason.
pub(super) fn repair_events(path: &std::path::Path, id: &str) -> Vec<(Option<i64>, String, Option<String>)> {
    let storage = sqlite(path);
    locus_kit::schema::open_current(&storage, false).unwrap();
    let events = storage.audit_log().events_for_row(persistence_kit::row_key_derivation::deterministic_row_key(id)).unwrap();
    let _ = storage.close();
    events.into_iter().filter(|event| event.verb == locus_kit::access_field_repair::VERB)
        .map(|event| (event.before_adjective, event.actor, event.reason)).collect()
}

/// The drawer's stored `content_fingerprint`, and the fingerprint its
/// stored row decodes to, as every drawer write computes it.
pub(super) fn fingerprints(path: &std::path::Path, id: &str) -> (Option<Vec<u8>>, Vec<u8>) {
    use locus_kit::drawer_store::DrawerStore;
    let drawer = locus_kit::drawer_store_sqlite::SqliteDrawerStore::from_path(&path.display().to_string(),
        1_800_000_000_000, None, 5.0).unwrap().get_drawer(id).unwrap().unwrap();
    let storage = sqlite(path);
    locus_kit::schema::open_current(&storage, false).unwrap();
    let rows = storage.row_store().query("drawers",
        Some(&StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(id.into()))), &[], Some(1), None).unwrap();
    let (uuid, _) = locus_kit::fact_source_regrade::estate_identity(storage.row_store().as_ref()).unwrap();
    let _ = storage.close();
    let stored = match rows.first().and_then(|row| row.get("content_fingerprint")) {
        Some(TypedValue::Blob(bytes)) => Some(bytes.clone()),
        _ => None,
    };
    let expected = locus_kit::drawer_fingerprint::EstateFingerprintFamilies::new(locus_kit::drawer_fingerprint::uuid_text(&uuid)).fingerprint(&drawer);
    (stored, expected.wire_bytes().to_vec())
}
