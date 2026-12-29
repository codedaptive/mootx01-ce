use persistence_kit::pg_test_support::TestDatabase;
use persistence_kit::sql_quoting::{quote_identifier, quote_string_literal};
use persistence_kit_schema_migrations::{mint_schema_upgrade_admission, upgrade_storage_layout};
use persistence_kit_schema_migrations::SchemaMigrationError;
use super::support::*;
use super::support_catalog::*;

#[test]
fn a_failed_archive_moves_nothing() {
    let Some(db) = TestDatabase::from_env("a_failed_archive_moves_nothing") else {
        return;
    };
    let mut c = raw(&db);
    create_items(&mut c, OLD_FORM_SIMPLE, &["alpha", "beta"]);
    let before = relations_in(&mut c, OLD_FORM_SIMPLE);
    assert!(before.len() >= 2, "the items table and its key index: {before:?}");
    let base = archived_name(&mut c, OLD_FORM_SIMPLE, "items");
    run(
        &mut c,
        &format!(
            "CREATE SCHEMA {arch}; \
             CREATE TABLE {arch}.{m} (\"archived_name\" TEXT PRIMARY KEY, \"source_schema\" TEXT NOT NULL, \
             \"source_name\" TEXT NOT NULL, \"relkind\" TEXT NOT NULL); \
             INSERT INTO {arch}.{m} VALUES ({name}, 'pk_elsewhere', 'gone', 'r')",
            arch = quote_identifier(ARCHIVE_SCHEMA_NAME),
            m = quote_identifier(ARCHIVE_MANIFEST_TABLE_NAME),
            name = quote_string_literal(&base),
        ),
    );
    let manifest_before = manifest_rows(&mut c);
    assert_eq!(manifest_before, [format!("pk_elsewhere|gone|{base}|r")], "the setup manifest holds one row");
    let archive_before = relations_in(&mut c, ARCHIVE_SCHEMA_NAME);

    let err = upgrade_storage_layout(&storage(&db), Some(&mint_schema_upgrade_admission())).expect_err("the manifest insert violates its key");

    match &err {
        SchemaMigrationError::Storage(persistence_kit::StorageError::BackendError { underlying }) => {
            assert!(underlying.starts_with("archive: "), "the error names the archive: {underlying}");
            assert!(underlying.contains("manifest"), "the failure is the manifest's key: {underlying}");
        }
        other => panic!("expected a backend error, got {other:?}"),
    }
    assert_eq!(relations_in(&mut c, OLD_FORM_SIMPLE), before, "every relation is back under its original name");
    assert_eq!(
        relations_in(&mut c, ARCHIVE_SCHEMA_NAME),
        archive_before,
        "nothing was left in moot_archive but the manifest and its key index",
    );
    assert_eq!(
        rows(
            &mut c,
            &format!(
                "SELECT \"label\", \"n\"::text FROM {}.\"items\" ORDER BY \"label\"",
                quote_identifier(OLD_FORM_SIMPLE),
            ),
        ),
        ["alpha|1", "beta|2"],
        "the table keeps its rows in place",
    );
    assert_eq!(manifest_rows(&mut c), manifest_before, "the manifest holds only the row that was there");
}

#[test]
fn a_schema_recreated_after_an_archive_is_archived_with_a_suffix() {
    let Some(db) = TestDatabase::from_env("a_schema_recreated_after_an_archive_is_archived_with_a_suffix") else {
        return;
    };
    let mut c = raw(&db);
    create_items(&mut c, OLD_FORM_SIMPLE, &["alpha", "beta"]);
    let first = archive(&db);
    assert_eq!(first.len(), 2, "the items table and its key index: {first:?}");
    let items = archived_name(&mut c, OLD_FORM_SIMPLE, "items");

    run(
        &mut c,
        &format!(
            "CREATE TABLE {}.\"items\" (\"label\" TEXT PRIMARY KEY, \"n\" BIGINT NOT NULL); \
             INSERT INTO {}.\"items\" VALUES ('again', 9)",
            quote_identifier(OLD_FORM_SIMPLE),
            quote_identifier(OLD_FORM_SIMPLE),
        ),
    );

    let second = archive(&db);

    assert_eq!(second.len(), 2, "the re-created items table and its key index: {second:?}");
    for r in &second {
        let plain = archived_name(&mut c, &r.source_schema, &r.source_name);
        assert_eq!(r.archived_name, format!("{plain}_2"), "{}.{} gets the suffix", r.source_schema, r.source_name);
    }
    assert_eq!(
        rows(&mut c, &format!("SELECT \"label\", \"n\"::text FROM {}", in_archive(&items))),
        ["alpha|1", "beta|2"],
        "the first run's table is untouched",
    );
    assert_eq!(
        rows(&mut c, &format!("SELECT \"label\" FROM {}", in_archive(&format!("{items}_2")))),
        ["again"],
        "the re-created table sits beside it under the suffixed name",
    );
}
