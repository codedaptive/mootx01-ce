// codechi:test rit
//! The hop on a stored estate: legacy rows converted, the rest left, the stamp, and refused stamps.
use std::sync::Arc;
use persistence_kit::{BackendConfiguration, SchemaDeclaration, StorageError, TypedValue};
use genius_locus_kit::{
    estate_format::{EstateFormatStore, EstateFormatVersion},
    legacy_wire_form_fix_it, unconverted_wire_form_fix_it, GrantLifetime, GrantScope, GrantStore, GrantStoreError,
};
use genius_locus_kit_migrations::{migrate_grant_wire_form, GrantWireFormMigrationError, GrantWireFormMigrationReport};

use super::support::{columns, estate, grant, s, set_columns, vectors, NOW};

#[test]
fn a_format_1_16_estate_converts_every_legacy_row_leaves_the_rest_and_stamps_1_17_once() {
    let vectors = vectors();
    let (db, storage) = estate(EstateFormatVersion::V1_16);
    let store = GrantStore::new(Arc::clone(&storage)).unwrap();
    let new_scope = r#"{"type":"wholeEstate"}"#;
    let new_lifetime = r#"{"type":"permanent"}"#;
    let mut legacy = Vec::new();
    for v in vectors["legacy"].as_array().unwrap() {
        let g = grant(GrantScope::WholeEstate, GrantLifetime::Permanent, 1_780_272_000.0);
        store.insert(&g).unwrap();
        let (scope, lifetime) = if s(v, "column") == "scope_json" { (s(v, "json"), new_lifetime) } else { (new_scope, s(v, "json")) };
        set_columns(storage.as_ref(), g.id, scope, lifetime);
        // Refused at read before the hop, with the fix-it naming `mootx01 upgrade`.
        let column = s(v, "column");
        assert_eq!(store.get(g.id).map(|_| ()), Err(GrantStoreError::LegacyWireForm {
            column: column.to_string(), fix_it: legacy_wire_form_fix_it(column) }), "{v}");
        legacy.push((g.id, v.clone()));
    }
    let current = grant(GrantScope::Wing("study".into()), GrantLifetime::DecayWindow { seconds: 60 }, 1_780_272_000.0);
    store.insert(&current).unwrap();
    let current_columns = columns(storage.as_ref(), current.id);
    let corrupt = grant(GrantScope::WholeEstate, GrantLifetime::Permanent, 1_780_272_000.0);
    store.insert(&corrupt).unwrap();
    set_columns(storage.as_ref(), corrupt.id, "not json", r#"{"until":{"_0":1}}"#);
    // Legacy-shaped but not convertible: refused at read with the fix-it, so
    // the hop must name it rather than leave it silent.
    let stuck = grant(GrantScope::WholeEstate, GrantLifetime::Permanent, 1_780_272_000.0);
    store.insert(&stuck).unwrap();
    set_columns(storage.as_ref(), stuck.id, r#"{"singleRow":{"_0":"not-a-uuid"}}"#, r#"{"type":"permanent"}"#);

    let report = migrate_grant_wire_form(Arc::clone(&storage), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW).unwrap();
    let mut unreadable = report.unreadable_ids.clone();
    unreadable.sort();
    let mut expected = vec![corrupt.id.to_string(), stuck.id.to_string()];
    expected.sort();
    assert_eq!(report.converted, legacy.len());
    assert_eq!(unreadable, expected, "every row the hop cannot convert is named by id");
    assert_eq!(EstateFormatStore::new(Arc::clone(&storage)).read_if_present().unwrap(), Some(EstateFormatVersion::V1_17));

    // A fresh storage reads the file as written.
    let reopened = db.storage();
    let reader = GrantStore::new(Arc::clone(&reopened)).unwrap();
    for (id, v) in &legacy {
        let (scope, lifetime) = columns(reopened.as_ref(), *id);
        let converted = if s(v, "column") == "scope_json" { &scope } else { &lifetime };
        assert_eq!(converted, s(v, "converted"), "{v}");
        assert!(reader.get(*id).unwrap().is_some(), "{v}");
    }
    assert_eq!(columns(reopened.as_ref(), current.id), current_columns, "a row already in the new form is untouched");
    assert_eq!(columns(reopened.as_ref(), corrupt.id), ("not json".to_string(), r#"{"until":{"_0":1}}"#.to_string()),
        "a row in neither form is left for the read path to refuse");
    assert!(matches!(reader.get(corrupt.id), Err(GrantStoreError::CorruptRow(_))));
    // The hop has run and the estate is at 1.17, so rerunning upgrade cannot
    // convert the row: it stays refused, and the fix-it names the grant for
    // the owner to re-issue.
    assert_eq!(reader.get(stuck.id).map(|_| ()), Err(GrantStoreError::UnconvertedWireForm {
        id: stuck.id, column: "scope_json".to_string(),
        fix_it: unconverted_wire_form_fix_it(&stuck.id, "scope_json") }));

    // A second run is a no-op on a 1.17 stamp.
    assert_eq!(migrate_grant_wire_form(Arc::clone(&reopened), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW + 1).unwrap(), GrantWireFormMigrationReport::default());
}

macro_rules! populated_historical_grants {
    ($name:ident, $stored:expr, $composite:expr, $ledger_sql:expr) => {
        #[test]
        fn $name() {
            let (db, storage) = estate(EstateFormatVersion::V1_16);
            let store = GrantStore::new(Arc::clone(&storage)).unwrap();
            let g = grant(GrantScope::Wing("study".into()), GrantLifetime::Permanent, 1_780_272_000.0);
            store.insert(&g).unwrap();
            set_columns(storage.as_ref(), g.id, r#"{"wing":{"_0":"study"}}"#, r#"{"permanent":{}}"#);
            let mut expected = storage.row_store().query("grants", None, &[], None, None).unwrap().remove(0).values;
            expected.insert("scope_json".into(), TypedValue::Text(r#"{"type":"wing","name":"study"}"#.into()));
            expected.insert("lifetime_json".into(), TypedValue::Text(r#"{"type":"permanent"}"#.into()));
            let path = match &storage.configuration().backend {
                BackendConfiguration::Sqlite { path, .. } => path.clone(),
                _ => panic!("expected SQLite fixture"),
            };
            drop(store);
            drop(storage);
            let connection = rusqlite::Connection::open(path).unwrap();
            assert_eq!(connection.execute($ledger_sql, []).unwrap(), 1);

            let reopened = db.storage();
            assert_eq!(reopened.current_schema_version_for("GeniusLocusKit.grants").unwrap(), $stored);
            assert_eq!(reopened.current_schema_version_for("GeniusLocusKit").unwrap(), $composite);
            let schema = SchemaDeclaration::new("GeniusLocusKit.grants", 26, vec![GrantStore::grants_table()]);
            assert_eq!(reopened.open_existing(&schema), Err(StorageError::FrozenSchemaRequiresMigration {
                kit_id: "GeniusLocusKit.grants".into(), stored_version: $stored, declared_version: 26,
            }));
            assert_eq!(EstateFormatStore::new(Arc::clone(&reopened)).read_if_present().unwrap(), Some(EstateFormatVersion::V1_16));
            let before: (String, String) = connection.query_row(
                "SELECT scope_json, lifetime_json FROM grants WHERE id = ?1", [g.id.to_string()],
                |row| Ok((row.get(0)?, row.get(1)?)),
            ).unwrap();
            assert_eq!(before, (r#"{"wing":{"_0":"study"}}"#.into(), r#"{"permanent":{}}"#.into()));
            drop(connection);

            let admission = persistence_kit_schema_migrations::mint_schema_upgrade_admission();
            let result = migrate_grant_wire_form(Arc::clone(&reopened), Some(&admission), NOW);
            assert!(result.is_ok(), "admitted migration failed: {result:?}");
            let report = result.unwrap();
            assert_eq!(report.converted, 1);
            assert!(report.unreadable_ids.is_empty());
            assert_eq!(reopened.current_schema_version_for("GeniusLocusKit.grants").unwrap(), 26);
            assert_eq!(reopened.current_schema_version_for("GeniusLocusKit").unwrap(), $composite);
            assert_eq!(EstateFormatStore::new(Arc::clone(&reopened)).read_if_present().unwrap(), Some(EstateFormatVersion::V1_17));
            let rows = reopened.row_store().query("grants", None, &[], None, None).unwrap();
            assert_eq!(rows.len(), 1);
            assert_eq!(rows[0].values, expected);
            assert_eq!(migrate_grant_wire_form(Arc::clone(&reopened), Some(&admission), NOW + 1).unwrap(), GrantWireFormMigrationReport::default());
            assert_eq!(reopened.current_schema_version_for("GeniusLocusKit").unwrap(), $composite);
            assert_eq!(reopened.current_schema_version_for("GeniusLocusKit.grants").unwrap(), 26);
            assert_eq!(EstateFormatStore::new(Arc::clone(&reopened)).read_if_present().unwrap(), Some(EstateFormatVersion::V1_17));
            let rows = reopened.row_store().query("grants", None, &[], None, None).unwrap();
            assert_eq!(rows.len(), 1);
            assert_eq!(rows[0].values, expected);
        }
    };
}

populated_historical_grants!(populated_grants_at_21_upgrade_preserves_rows, 21, 0,
    "UPDATE _storagekit_migrations SET version = 21 WHERE kit_id = 'GeniusLocusKit.grants'");
populated_historical_grants!(populated_grants_without_ledger_upgrade_preserves_rows, 0, 60,
    "UPDATE _storagekit_migrations SET kit_id = 'GeniusLocusKit', version = 60 WHERE kit_id = 'GeniusLocusKit.grants'");

#[test]
fn any_other_stamp_is_refused_without_change() {
    let (_db, storage) = estate(EstateFormatVersion::V1_15);
    let store = GrantStore::new(Arc::clone(&storage)).unwrap();
    let g = grant(GrantScope::WholeEstate, GrantLifetime::Permanent, 1_780_272_000.0);
    store.insert(&g).unwrap();
    set_columns(storage.as_ref(), g.id, r#"{"wholeEstate":{}}"#, r#"{"permanent":{}}"#);
    assert_eq!(migrate_grant_wire_form(Arc::clone(&storage), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW),
        Err(GrantWireFormMigrationError::UnsupportedFormat(Some(EstateFormatVersion::V1_15))));
    assert_eq!(columns(storage.as_ref(), g.id), (r#"{"wholeEstate":{}}"#.to_string(), r#"{"permanent":{}}"#.to_string()));
    assert_eq!(EstateFormatStore::new(Arc::clone(&storage)).read_if_present().unwrap(), Some(EstateFormatVersion::V1_15));
}
