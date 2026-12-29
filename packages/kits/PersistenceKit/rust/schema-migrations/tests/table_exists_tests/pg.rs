// codechi:test zit

use crate::common::TestDatabase;
use persistence_kit::error::StorageError;
use persistence_kit::schema::{Migration, SchemaDeclaration, SchemaOperation};
use persistence_kit::Storage;
use super::support::*;
use super::support_assertions::*;


#[test]
fn pg_table_exists_is_false_after_a_hop_drops_the_table() {
    let Some(db) = TestDatabase::from_env("pg_table_exists_dropped") else { return };
    let storage = storage_at(&db);
    assert_table_dropped_by_own_hop_is_absent(&storage, crate::admitted::pg);
}

#[test]
fn pg_table_exists_is_true_for_a_present_undeclared_table() {
    let Some(db) = TestDatabase::from_env("pg_table_exists_undeclared") else { return };
    let storage = storage_at(&db);
    storage.open(&schema(1, vec![table("t")])).expect("kit declares t");
    let raw = SchemaDeclaration::new(KIT, 2, vec![]).with_migrations(vec![Migration {
        from_version: 1,
        to_version: 2,
        operations: vec![SchemaOperation::Custom {
            sqlite: Some(RAW_T_DDL.to_string()),
            postgresql: Some(RAW_T_DDL.to_string()),
        }],
    }]);
    crate::admitted::pg(&storage, &raw).expect("the raw hop creates raw_t");
    assert_eq!(storage.table_exists("raw_t"), Ok(true), "a raw table no declaration names is present");
    assert_eq!(storage.table_exists("t"), Ok(true), "control: the declared table is present");
}

#[test]
fn pg_table_exists_is_false_for_a_view_and_for_an_index() {
    let Some(db) = TestDatabase::from_env("pg_table_exists_view_index") else { return };
    let storage = storage_at(&db);
    storage.open(&schema(1, vec![table("t")])).expect("kit declares t");
    let objects = SchemaDeclaration::new(KIT, 2, vec![]).with_migrations(vec![Migration {
        from_version: 1,
        to_version: 2,
        operations: vec![
            SchemaOperation::Custom {
                sqlite: Some(VIEW_V_DDL.to_string()),
                postgresql: Some(VIEW_V_DDL.to_string()),
            },
            SchemaOperation::Custom {
                sqlite: Some(INDEX_T_ID_DDL.to_string()),
                postgresql: Some(INDEX_T_ID_DDL.to_string()),
            },
        ],
    }]);
    crate::admitted::pg(&storage, &objects).expect("the hop creates a view and an index");
    assert_eq!(storage.table_exists("v"), Ok(false), "a view is not a base table");
    assert_eq!(storage.table_exists("idx_t_id"), Ok(false), "an index is not a base table");
    assert_eq!(storage.table_exists("t"), Ok(true), "control: the base table t is present");
}

