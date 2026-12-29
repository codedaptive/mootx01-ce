// codechi:test rit
use std::collections::BTreeMap;

use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use persistence_kit::{SchemaDeclaration, TypedValue};

use crate::scratch::ScratchDir;

use super::support::{assert_nothing_refused, check, db, reopened, sqlite, Outcome, NOW};

fn unregistered_format_table(path: &str, row: bool) {
    let writer = sqlite(path);
    writer.open(&SchemaDeclaration::new("UnregisteredFormatTable", 1, EstateFormatStore::schema_declaration().tables))
        .expect("format table under another kit");
    if row {
        let current = EstateFormatVersion::CURRENT;
        writer.row_store().upsert("glk_estate_format", BTreeMap::from([
            ("id".to_string(), TypedValue::Text("estate-format".into())),
            ("major".to_string(), TypedValue::Int(current.major as i64)),
            ("minor".to_string(), TypedValue::Int(current.minor as i64)),
            ("updated_at".to_string(), TypedValue::Timestamp(NOW)),
        ]), &["id".to_string()]).expect("format row");
    }
    assert_eq!(writer.current_schema_version_for("GLKEstateFormat").unwrap(), 0);
}

#[test]
fn an_unregistered_format_table_with_a_readable_current_row_opens_on_a_reopened_estate() {
    let scratch = ScratchDir::new("reopen-stamp-unregistered-row");
    let path = db(&scratch);
    unregistered_format_table(&path, true);
    let (wrapper, storage) = reopened(&path);
    assert_eq!(check(&storage), Outcome::Accepted);
    assert_nothing_refused(&wrapper);
}

#[test]
fn an_unregistered_format_table_with_no_row_is_migration_required_on_a_reopened_estate() {
    let scratch = ScratchDir::new("reopen-stamp-unregistered-empty");
    let path = db(&scratch);
    unregistered_format_table(&path, false);
    let (wrapper, storage) = reopened(&path);
    assert_eq!(check(&storage), Outcome::MigrationRequired);
    assert_nothing_refused(&wrapper);
}

#[test]
fn a_registered_format_table_with_no_row_is_a_storage_failure_on_a_reopened_estate() {
    let scratch = ScratchDir::new("reopen-stamp-registered-empty");
    let path = db(&scratch);
    sqlite(&path).migrate(&EstateFormatStore::schema_declaration()).expect("format schema");
    let (wrapper, storage) = reopened(&path);
    assert_eq!(check(&storage), Outcome::Storage);
    assert_nothing_refused(&wrapper);
}

#[test]
fn a_registered_singleton_with_a_noninteger_component_is_a_storage_failure_on_a_reopened_estate() {
    for column in ["major", "minor"] {
        let scratch = ScratchDir::new("reopen-stamp-malformed");
        let path = db(&scratch);
        let writer = sqlite(&path);
        writer.migrate(&EstateFormatStore::schema_declaration()).expect("format schema");
        let mut values = BTreeMap::from([
            ("id".to_string(), TypedValue::Text("estate-format".into())),
            ("major".to_string(), TypedValue::Int(1)),
            ("minor".to_string(), TypedValue::Int(19)),
            ("updated_at".to_string(), TypedValue::Timestamp(NOW)),
        ]);
        values.insert(column.to_string(), TypedValue::Text("not-a-number".into()));
        writer.row_store().upsert("glk_estate_format", values, &["id".to_string()]).expect("malformed row");
        let (wrapper, storage) = reopened(&path);
        assert_eq!(check(&storage), Outcome::Storage, "a noninteger {column}");
        assert_nothing_refused(&wrapper);
    }
}
