// codechi:test zit
//! InMemory refuses a bad table name at open and migrate.

use persistence_kit::schema::{IndexDeclaration, Migration, SchemaOperation};
use persistence_kit::Storage;
use super::support::*;

// ─────────────────────────────────────────────────────────────────
// R1-R5 on InMemory
// ─────────────────────────────────────────────────────────────────

/// R1 (InMemory): `open` with a table named `a"b` is refused with that exact
/// name. No table is held afterwards and the stored version is still 0.
#[test]
fn inmemory_open_refuses_a_table_name_with_a_double_quote() {
    let storage = inmemory();
    assert_eq!(storage.open(&schema(1, vec![table(r#"a"b"#)])), Err(refused(r#"a"b"#)));
    assert!(!inmemory_has_table(&storage, r#"a"b"#), "no table named a\"b may be held");
    assert_eq!(storage.current_schema_version_for(KIT).unwrap(), 0, "a refused open stamps nothing");
}

/// R2 (InMemory): `open` with a table named `9abc` is refused with that exact
/// name. The table is not held and the stored version is still 0.
#[test]
fn inmemory_open_refuses_a_table_name_that_starts_with_a_digit() {
    let storage = inmemory();
    assert_eq!(storage.open(&schema(1, vec![table("9abc")])), Err(refused("9abc")));
    assert!(!inmemory_has_table(&storage, "9abc"), "no table named 9abc may be held");
    assert_eq!(storage.current_schema_version_for(KIT).unwrap(), 0, "a refused open stamps nothing");
}

/// R3 (InMemory): an index whose table is `bad-name` refuses the whole `open`.
/// The valid table `t_ok` declared alongside it is not held afterwards.
#[test]
fn inmemory_open_refuses_an_index_on_a_bad_table_and_creates_no_valid_table() {
    let storage = inmemory();
    let bad_index = IndexDeclaration::new("idx_bad", "bad-name", vec!["id".to_string()]);
    let declared = schema(1, vec![table("t_ok")]).with_indices(vec![bad_index]);
    assert_eq!(storage.open(&declared), Err(refused("bad-name")));
    assert!(!inmemory_has_table(&storage, "t_ok"), "the valid table must not be held when the open is refused");
    assert_eq!(storage.current_schema_version_for(KIT).unwrap(), 0, "a refused open stamps nothing");
}

/// R4 (InMemory): an estate opened at version 1 and migrated to version 2 by a
/// hop that creates `x"y` is refused by name. The stored version stays 1 and
/// `x"y` is not held.
#[test]
fn inmemory_migrate_refuses_a_create_table_hop_with_a_bad_name_and_keeps_the_version() {
    let storage = inmemory();
    storage.open(&schema(1, vec![table("t_ok")])).expect("v1 opens");
    assert_eq!(storage.current_schema_version_for(KIT).unwrap(), 1);

    let v2 = schema(2, vec![table("t_ok")]).with_migrations(vec![Migration {
        from_version: 1,
        to_version: 2,
        operations: vec![SchemaOperation::CreateTable(table(r#"x"y"#))],
    }]);
    assert_eq!(storage.migrate(&v2), Err(refused(r#"x"y"#)));
    assert_eq!(storage.current_schema_version_for(KIT).unwrap(), 1, "the stored version must not move");
    assert!(!inmemory_has_table(&storage, r#"x"y"#), "no table named x\"y may be held");
}

/// R5 (InMemory): with the tables declared as `t_ok`, `a"b`, `9abc`, the error
/// names `a"b`, the first failing name in declaration order. Nothing is held.
#[test]
fn inmemory_open_names_the_first_failing_table_in_declaration_order() {
    let storage = inmemory();
    let declared = schema(1, vec![table("t_ok"), table(r#"a"b"#), table("9abc")]);
    assert_eq!(storage.open(&declared), Err(refused(r#"a"b"#)));
    assert!(!inmemory_has_table(&storage, "t_ok"), "no table may be held by a refused open");
    assert!(!inmemory_has_table(&storage, "9abc"), "no table may be held by a refused open");
}
