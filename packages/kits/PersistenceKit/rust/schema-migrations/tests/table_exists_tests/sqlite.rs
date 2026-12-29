// codechi:test zit

#[cfg(feature = "test-support")]
use persistence_kit::error::StorageError;
use persistence_kit::schema::{Migration, SchemaDeclaration};
use persistence_kit::Storage;
use super::support::*;
use super::support_assertions::*;


#[test]
fn sqlite_table_exists_is_false_after_a_hop_drops_the_table() {
    let storage = sqlite_scratch("tex_sqlite_dropped");
    assert_table_dropped_by_own_hop_is_absent(&*storage, crate::admitted::sqlite);
}

#[test]
fn sqlite_table_exists_is_true_for_a_present_undeclared_table() {
    let storage = sqlite_scratch("tex_sqlite_undeclared");
    storage.open(&schema(1, vec![table("t")])).expect("kit declares t");
    let raw = SchemaDeclaration::new(KIT, 2, vec![]).with_migrations(vec![Migration {
        from_version: 1,
        to_version: 2,
        operations: vec![sqlite_only(RAW_T_DDL)],
    }]);
    crate::admitted::sqlite(&storage, &raw).expect("the raw hop creates raw_t");
    assert_eq!(storage.table_exists("raw_t"), Ok(true), "a raw table no declaration names is present");
    assert_eq!(storage.table_exists("t"), Ok(true), "control: the declared table is present");
}

#[test]
fn sqlite_table_exists_is_false_for_a_declared_table_that_is_physically_absent() {
    let storage = sqlite_scratch("tex_sqlite_declared_absent");
    storage.open(&schema(1, vec![table("t")])).expect("kit tx declares t");
    assert_eq!(storage.table_exists("t"), Ok(true), "control: t is present before the drop");
    storage.open(&SchemaDeclaration::new(OTHER_KIT, 0, vec![])).expect("kit tx_other records version 0");
    let other = SchemaDeclaration::new(OTHER_KIT, 2, vec![]).with_migrations(vec![
        Migration { from_version: 0, to_version: 1, operations: vec![] },
        Migration {
            from_version: 1,
            to_version: 2,
            operations: vec![sqlite_only(r#"DROP TABLE "t""#)],
        },
    ]);
    crate::admitted::sqlite(&storage, &other).expect("kit tx_other's hop drops t with raw SQL");
    assert_eq!(
        storage.table_exists("t"),
        Ok(false),
        "a declared table that is physically absent answers false"
    );
}

#[test]
fn sqlite_table_exists_is_false_for_a_view_and_for_an_index() {
    let storage = sqlite_scratch("tex_sqlite_view_index");
    storage.open(&schema(1, vec![table("t")])).expect("kit declares t");
    let objects = SchemaDeclaration::new(KIT, 2, vec![]).with_migrations(vec![Migration {
        from_version: 1,
        to_version: 2,
        operations: vec![sqlite_only(VIEW_V_DDL), sqlite_only(INDEX_T_ID_DDL)],
    }]);
    crate::admitted::sqlite(&storage, &objects).expect("the hop creates a view and an index");
    assert_eq!(storage.table_exists("v"), Ok(false), "a view is not a base table");
    assert_eq!(storage.table_exists("idx_t_id"), Ok(false), "an index is not a base table");
    assert_eq!(storage.table_exists("t"), Ok(true), "control: the base table t is present");
}

#[test]
fn sqlite_table_exists_ignores_a_temp_table_of_the_same_name() {
    let storage = sqlite_scratch("tex_sqlite_temp");
    let temp_hop = Migration {
        from_version: 0,
        to_version: 1,
        operations: vec![sqlite_only(TEMP_S_DDL)],
    };
    storage.open(&schema(0, vec![])).unwrap();
    crate::admitted::sqlite(&storage, &schema(1, vec![table("t")]).with_migrations(vec![temp_hop]))
        .expect("the hop creates temp table s");
    assert_eq!(storage.table_exists("s"), Ok(false), "a temp table is not a table of main");
    assert_eq!(storage.table_exists("t"), Ok(true), "control: main's t is present");
}
