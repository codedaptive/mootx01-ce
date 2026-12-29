// codechi:test zit
use crate::common;
use common::ScratchDir;
use persistence_kit::schema::{IndexDeclaration, Migration, SchemaOperation};
use persistence_kit::Storage;
use super::support::*;


#[test]
fn sqlite_open_refuses_a_table_name_with_a_double_quote() {
    let dir = ScratchDir::new("tnr_sqlite_r1");
    let path = dir.file("estate.db");
    let storage = sqlite_at(&path);
    assert_eq!(storage.open(&schema(1, vec![table(r#"a"b"#)])), Err(refused(r#"a"b"#)));
    assert!(!sqlite_has_table(&path, r#"a"b"#), "no table named a\"b may be left behind");
    assert_eq!(storage.current_schema_version_for(KIT).unwrap(), 0, "a refused open stamps nothing");
}

#[test]
fn sqlite_open_refuses_a_table_name_that_starts_with_a_digit() {
    let dir = ScratchDir::new("tnr_sqlite_r2");
    let path = dir.file("estate.db");
    let storage = sqlite_at(&path);
    assert_eq!(storage.open(&schema(1, vec![table("9abc")])), Err(refused("9abc")));
    assert!(!sqlite_has_table(&path, "9abc"), "no table named 9abc may be left behind");
    assert_eq!(storage.current_schema_version_for(KIT).unwrap(), 0, "a refused open stamps nothing");
}

#[test]
fn sqlite_open_refuses_an_index_on_a_bad_table_and_creates_no_valid_table() {
    let dir = ScratchDir::new("tnr_sqlite_r3");
    let path = dir.file("estate.db");
    let storage = sqlite_at(&path);
    let bad_index = IndexDeclaration::new("idx_bad", "bad-name", vec!["id".to_string()]);
    let declared = schema(1, vec![table("t_ok")]).with_indices(vec![bad_index]);
    assert_eq!(storage.open(&declared), Err(refused("bad-name")));
    assert!(!sqlite_has_table(&path, "t_ok"), "the valid table must not be created when the open is refused");
    assert_eq!(storage.current_schema_version_for(KIT).unwrap(), 0, "a refused open stamps nothing");
}

#[test]
fn sqlite_migrate_refuses_a_create_table_hop_with_a_bad_name_and_keeps_the_version() {
    let dir = ScratchDir::new("tnr_sqlite_r4");
    let path = dir.file("estate.db");
    let storage = sqlite_at(&path);
    storage.open(&schema(1, vec![table("t_ok")])).expect("v1 opens");
    assert_eq!(storage.current_schema_version_for(KIT).unwrap(), 1);

    let v2 = schema(2, vec![table("t_ok")]).with_migrations(vec![Migration {
        from_version: 1,
        to_version: 2,
        operations: vec![SchemaOperation::CreateTable(table(r#"x"y"#))],
    }]);
    assert_eq!(storage.migrate(&v2), Err(refused(r#"x"y"#)));
    assert_eq!(storage.current_schema_version_for(KIT).unwrap(), 1, "the stored version must not move");
    assert!(!sqlite_has_table(&path, r#"x"y"#), "no table named x\"y may be left behind");
}

#[test]
fn sqlite_open_names_the_first_failing_table_in_declaration_order() {
    let dir = ScratchDir::new("tnr_sqlite_r5");
    let path = dir.file("estate.db");
    let storage = sqlite_at(&path);
    let declared = schema(1, vec![table("t_ok"), table(r#"a"b"#), table("9abc")]);
    assert_eq!(storage.open(&declared), Err(refused(r#"a"b"#)));
    assert!(!sqlite_has_table(&path, "t_ok"), "no table may be created by a refused open");
    assert!(!sqlite_has_table(&path, "9abc"), "no table may be created by a refused open");
}
