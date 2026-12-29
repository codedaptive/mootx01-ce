// codechi:test zit
//! PostgreSQL refuses a bad table name at open and migrate; the probes see what it created.

use persistence_kit::schema::{IndexDeclaration, Migration, SchemaOperation};
use persistence_kit::Storage;
use super::support::*;
use super::support_c2::*;

/// Positive control for the PostgreSQL probe: a table a successful open
/// created is found, and an absent one is not. Passing this proves the
/// "nothing left behind" assertions of this suite can fail.
// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn pg_probe_sees_a_table_the_storage_created() {
    let Some(db) = url() else { return };
    let storage = storage_at(&db);
    storage.open(&schema(1, vec![table("t_ok")])).expect("a valid name opens");
    assert!(pg_has_table(&db, "t_ok"), "the probe must see a table that exists");
    assert!(pg_has_table(&db, META_TABLE), "the probe must see the version meta table a successful open created");
    assert!(!pg_has_table(&db, "t_missing"), "the probe must not invent a table");
}

/// R1 (PostgreSQL): `open` with a table named `a"b` is refused with that exact
/// name before any SQL runs. Afterwards no relation named `a"b` and no version
/// meta table exist in the estate schema.
// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn pg_open_refuses_a_table_name_with_a_double_quote() {
    let Some(db) = url() else { return };
    let storage = storage_at(&db);
    assert_eq!(storage.open(&schema(1, vec![table(r#"a"b"#)])), Err(refused(r#"a"b"#)));
    assert_nothing_left_behind(&db, &[r#"a"b"#]);
}

/// R2 (PostgreSQL): `open` with a table named `9abc` is refused with that exact
/// name. A leading digit is outside `[A-Za-z_]`. Neither the table nor the
/// version meta table is created.
#[test]
fn pg_open_refuses_a_table_name_that_starts_with_a_digit() {
    let Some(db) = url() else { return };
    let storage = storage_at(&db);
    assert_eq!(storage.open(&schema(1, vec![table("9abc")])), Err(refused("9abc")));
    assert_nothing_left_behind(&db, &["9abc"]);
}

/// R3 (PostgreSQL): an index whose table is `bad-name` refuses the whole
/// `open`, even though the schema also declares the valid table `t_ok`. The
/// index's table name is checked before any table is created, so neither
/// `t_ok` nor the version meta table may exist afterwards.
// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn pg_open_refuses_an_index_on_a_bad_table_and_creates_no_valid_table() {
    let Some(db) = url() else { return };
    let storage = storage_at(&db);
    let bad_index = IndexDeclaration::new("idx_bad", "bad-name", vec!["id".to_string()]);
    let declared = schema(1, vec![table("t_ok")]).with_indices(vec![bad_index]);
    assert_eq!(storage.open(&declared), Err(refused("bad-name")));
    assert_nothing_left_behind(&db, &["t_ok"]);
}

/// R4 (PostgreSQL): an estate opened at version 1 and migrated to version 2 by
/// a hop that creates `x"y` is refused by name. The stored version stays 1,
/// and `x"y` is not created.
#[test]
fn pg_migrate_refuses_a_create_table_hop_with_a_bad_name_and_keeps_the_version() {
    let Some(db) = url() else { return };
    let storage = storage_at(&db);
    storage.open(&schema(1, vec![table("t_ok")])).expect("v1 opens");
    assert_eq!(storage.current_schema_version_for(KIT).unwrap(), 1);

    let v2 = schema(2, vec![table("t_ok")]).with_migrations(vec![Migration {
        from_version: 1,
        to_version: 2,
        operations: vec![SchemaOperation::CreateTable(table(r#"x"y"#))],
    }]);
    assert_eq!(storage.migrate(&v2), Err(refused(r#"x"y"#)));
    assert_eq!(storage.current_schema_version_for(KIT).unwrap(), 1, "the stored version must not move");
    assert!(!pg_has_table(&db, r#"x"y"#), "no table named x\"y may be left behind");
}

/// R5 (PostgreSQL): with the tables declared as `t_ok`, `a"b`, `9abc`, the
/// error names `a"b`, the first failing name in declaration order. The later
/// `9abc` is not reported, and neither the valid `t_ok` declared before it nor
/// the version meta table is created.
// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn pg_open_names_the_first_failing_table_in_declaration_order() {
    let Some(db) = url() else { return };
    let storage = storage_at(&db);
    let declared = schema(1, vec![table("t_ok"), table(r#"a"b"#), table("9abc")]);
    assert_eq!(storage.open(&declared), Err(refused(r#"a"b"#)));
    assert_nothing_left_behind(&db, &["t_ok", "9abc"]);
}

/// Positive control for the PostgreSQL column probe: a column a successful
/// open created is found, and one it does not hold is not. The C2 migration
/// cases depend on this probe.
// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn pg_column_probe_sees_a_column_the_storage_created() {
    let Some(db) = url() else { return };
    let storage = storage_at(&db);
    storage.open(&base_v1()).expect("the base opens");
    assert!(pg_has_column(&db, "t_ok", "c_1"), "the probe must see a column that exists");
    assert!(!pg_has_column(&db, "t_ok", "new-name"), "the probe must not invent a column");
}
