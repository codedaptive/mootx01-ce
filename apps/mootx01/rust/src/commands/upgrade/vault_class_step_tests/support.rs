//! Fixtures shared by the tests in `vault_class_step_tests`.

use persistence_kit::storage::{BackendConfiguration, EstateConfiguration, Storage};
use persistence_kit::TypedValue;

/// A fresh connection to the fixture file.
pub(super) fn sqlite(path: &std::path::Path) -> persistence_kit::sqlite::SqliteStorage {
    persistence_kit::sqlite::SqliteStorage::new(EstateConfiguration::new(
        uuid::Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: path.display().to_string(), busy_timeout_secs: 5.0 },
    )).unwrap()
}

/// Every stored drawer row's operational bitmap by `addedBy`.
pub(super) fn stored_bitmaps(path: &std::path::Path) -> std::collections::BTreeMap<String, i64> {
    let storage = sqlite(path);
    locus_kit::schema::open_current(&storage, false).unwrap();
    let rows = storage.row_store().query("drawers", None, &[], None, None).unwrap();
    let _ = storage.close();
    rows.into_iter().filter_map(|row| {
        let Some(TypedValue::Text(added_by)) = row.get("addedBy") else { return None };
        match row.get("operationalBitmap") {
            Some(TypedValue::Bitmap(value)) | Some(TypedValue::Int(value)) => Some((added_by.clone(), *value)),
            _ => None,
        }
    }).collect()
}
