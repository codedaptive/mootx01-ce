use std::collections::BTreeMap;
use crate::common::raw_sqlite::raw_sqlite;
use crate::fingerprint_storage_support::{fixture, schema};
use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage, Storage, TypedValue};
use uuid::Uuid;

#[test]
fn fingerprint_storage_conformance() {
    let (fingerprint, bytes) = fixture();
    for scenario in ["stored-bytes", "raw-read", "short-blob"] {
        let scratch = crate::common::ScratchDir::new("fingerprint_storage");
        let path_str = scratch.path().join("estate.sqlite").to_string_lossy().into_owned();
        let config = EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::Sqlite {
            path: path_str.clone(), busy_timeout_secs: 5.0,
        });
        let storage = SqliteStorage::new(config).unwrap();
        storage.open(&schema()).unwrap();
        let value = match scenario {
            "stored-bytes" => TypedValue::Fingerprint(fingerprint),
            "raw-read" => TypedValue::Blob(bytes.clone()),
            _ => TypedValue::Blob(vec![1, 2, 3]),
        };
        storage.row_store().insert("items", BTreeMap::from([
            ("id".into(), TypedValue::Text("one".into())), ("fp".into(), value.clone()),
        ])).unwrap();
        if scenario == "stored-bytes" {
            let raw: Vec<u8> = raw_sqlite(&path_str)
                .query_row("SELECT fp FROM items", [], |row| row.get(0)).unwrap();
            assert_eq!(raw, bytes, "{scenario}");
        }
        let rows = storage.row_store().query("items", None, &[], None, None).unwrap();
        let expected = if scenario == "short-blob" { value } else { TypedValue::Fingerprint(fingerprint) };
        assert_eq!(rows[0].get("fp"), Some(&expected), "{scenario}");
        storage.close().unwrap();
    }
}
