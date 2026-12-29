use persistence_kit::pg_test_support::TestDatabase;
use persistence_kit::sql_quoting::quote_identifier;
use super::support::*;
use super::support_catalog::*;

#[test]
fn predicate_accepts_both_old_estate_id_forms() {
    let Some(db) = TestDatabase::from_env("predicate_accepts_both_old_estate_id_forms") else {
        return;
    };
    let mut c = raw(&db);
    for schema in ACCEPTED {
        create_items(&mut c, schema, &["a"]);
    }

    let got = archive(&db);

    let moved: std::collections::BTreeSet<String> = got.iter().map(|r| r.source_schema.clone()).collect();
    let accepted: std::collections::BTreeSet<String> = ACCEPTED.iter().map(|s| s.to_string()).collect();
    assert_eq!(moved, accepted, "exactly the accepted names are estate-ID schemas");
    for schema in ACCEPTED {
        assert!(relations_in(&mut c, schema).is_empty(), "{schema} is emptied");
        assert!(schema_exists(&mut c, schema), "{schema} still exists");
    }
}

#[test]
fn predicate_leaves_every_other_schema_name_alone() {
    let Some(db) = TestDatabase::from_env("predicate_leaves_every_other_schema_name_alone") else {
        return;
    };
    assert_eq!(REJECTED[1].len() - "pk_".len(), 31, "the 31-digit vector");
    assert_eq!(REJECTED[2].len() - "pk_".len(), 33, "the 33-digit vector");
    let mut c = raw(&db);
    for schema in REJECTED {
        create_items(&mut c, schema, &["kept"]);
    }

    let got = archive(&db);

    assert!(got.is_empty(), "no rejected name is moved: {got:?}");
    for schema in REJECTED {
        assert_eq!(
            rows(&mut c, &format!("SELECT \"label\" FROM {}.\"items\"", quote_identifier(schema))),
            ["kept"],
            "{schema} keeps its table and row",
        );
    }
    assert!(
        !relation_exists(&mut c, ARCHIVE_SCHEMA_NAME, ARCHIVE_MANIFEST_TABLE_NAME),
        "no manifest is created when nothing matches",
    );
}

#[test]
fn no_estate_id_schema_returns_nothing_and_creates_no_archive() {
    let Some(db) = TestDatabase::from_env("no_estate_id_schema_returns_nothing_and_creates_no_archive") else {
        return;
    };
    let mut c = raw(&db);
    run(&mut c, "CREATE SCHEMA \"not_moot\"; CREATE TABLE \"not_moot\".\"estate_rows\" (\"label\" TEXT PRIMARY KEY); \
                 INSERT INTO \"not_moot\".\"estate_rows\" VALUES ('estate');");

    let got = archive(&db);

    assert!(got.is_empty(), "nothing to archive: {got:?}");
    assert!(!schema_exists(&mut c, ARCHIVE_SCHEMA_NAME), "moot_archive is not created");
    assert_eq!(rows(&mut c, "SELECT \"label\" FROM \"not_moot\".\"estate_rows\""), ["estate"]);
}
