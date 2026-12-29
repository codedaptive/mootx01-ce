use std::collections::BTreeMap;
use crate::common::{postgres_storage::postgres_storage, TestDatabase};
use crate::fingerprint_storage_support::{fixture, schema};
use persistence_kit::{Storage, TypedValue};

#[test]
fn fingerprint_storage_conformance() {
    let Some(database) = TestDatabase::from_env("fingerprint_storage") else { return };
    let (fingerprint, bytes) = fixture();
    let storage = postgres_storage(&database);
    storage.open(&schema()).unwrap();
    let mut raw = postgres::Client::connect(database.url(), postgres::NoTls).unwrap();
    for scenario in ["stored-bytes", "raw-read"] {
        let value = if scenario == "stored-bytes" { TypedValue::Fingerprint(fingerprint) }
            else { TypedValue::Blob(bytes.clone()) };
        storage.row_store().insert("items", BTreeMap::from([
            ("id".into(), TypedValue::Text(scenario.into())), ("fp".into(), value),
        ])).unwrap();
        let stored: Vec<u8> = raw.query_one("SELECT fp FROM moot.items WHERE id = $1", &[&scenario]).unwrap().get(0);
        assert_eq!(stored, bytes, "{scenario}");
        let rows = storage.row_store().query("items", None, &[], None, None).unwrap();
        let row = rows.iter().find(|r| r.get("id") == Some(&TypedValue::Text(scenario.into()))).unwrap();
        assert_eq!(row.get("fp"), Some(&TypedValue::Fingerprint(fingerprint)), "{scenario}");
    }
    storage.close().unwrap();
}
