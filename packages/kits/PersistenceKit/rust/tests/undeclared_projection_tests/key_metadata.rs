// codechi:test zit
//! The store's own key metadata is never refused.

use crate::common;
use std::collections::BTreeMap;
use common::raw_sqlite::raw_sqlite;
use common::ScratchDir;
use persistence_kit::{
    BackendConfiguration, ColumnDeclaration, EstateCacheConfig, EstateConfiguration,
    EstateEncryptionConfig, SchemaDeclaration, SqliteStorage, Storage, TableDeclaration, TypedValue,
};
use uuid::Uuid;

// ---------------------------------------------------------------------------
// The store's own key metadata (contract C2, item 3)
// ---------------------------------------------------------------------------

/// A projection of a protected column on an encrypting estate omits `keyID`. The
/// store adds `keyID` to the select list after the check, so the read is not
/// refused for it. The caller gets the decrypted value and no `keyID`.
///
/// `drawers` is the protected-column table (`ROW_CRYPTO_PROTECTED_COLUMNS_BY_TABLE`:
/// `content`, `ssc_facts`, `subject`). Its declaration does not name `keyID`:
/// the encrypting write stamps it into a physical column the test adds after the
/// open. A check that ran over the store's own additions would refuse this read.
#[test]
fn sqlite_projection_of_a_protected_column_is_not_refused_for_the_store_key_id() {
    let dir = ScratchDir::new("pk_undeclared_keyid");
    let path = dir.file("estate.sqlite");
    let mut config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: path.clone(), busy_timeout_secs: 5.0 },
    );
    config.cache_config = EstateCacheConfig::disabled();
    config.encryption_config = EstateEncryptionConfig::row_encryption();
    let storage = SqliteStorage::new(config).expect("open encrypting sqlite storage");
    let schema = SchemaDeclaration::new(
        "UndeclaredProjectionDrawers",
        1,
        vec![TableDeclaration::new(
            "drawers",
            vec![
                ColumnDeclaration::text("id"),
                ColumnDeclaration::text("content"),
                ColumnDeclaration::text("subject").nullable(),
            ],
            vec!["id".to_owned()],
        )],
    );
    storage.open(&schema).expect("open schema");
    raw_sqlite(&path)
        .execute_batch(r#"ALTER TABLE "drawers" ADD COLUMN "keyID" TEXT"#)
        .expect("add the physical keyID column");
    storage
        .row_store()
        .insert(
            "drawers",
            BTreeMap::from([
                ("id".to_owned(), TypedValue::Text("d1".to_owned())),
                ("content".to_owned(), TypedValue::Text("original body".to_owned())),
                ("subject".to_owned(), TypedValue::Text("a summary of the body".to_owned())),
            ]),
        )
        .expect("insert on the encrypting estate");

    let rows = storage
        .row_store()
        .query_projected("drawers", &["id", "subject"], None, &[], None, None)
        .expect("a projection of declared columns is not refused for the store's keyID");
    assert_eq!(rows.len(), 1, "one drawer");
    assert_eq!(
        rows[0].get("subject"),
        Some(&TypedValue::Text("a summary of the body".to_owned())),
        "the protected column decrypts through the store's own keyID"
    );
    let mut keys: Vec<&str> = rows[0].values.keys().map(String::as_str).collect();
    keys.sort();
    assert_eq!(keys, vec!["id", "subject"], "the caller's projection carries no keyID");
}
