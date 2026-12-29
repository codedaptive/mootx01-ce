// codechi:test zit
//! Column drops and index hops keep the declared index exact.

use crate::schema_migrations_seam::inmemory_run_admitted_ladder;
use super::mutation_sites::assert_source_found;
use super::scan_helpers::{all_rows, hop, query_counted, query_rows, scan};
use super::support::{ITEMS, SOURCE_IDX, ab_index, eq, items_store, items_store_with, items_table, note_index, schema_v1, source_index, text};
use crate::error::StorageError;
use crate::schema::{ColumnDeclaration, IndexDeclaration, SchemaOperation};
use crate::storage::Storage;

#[test]
fn drop_column_of_an_indexed_column_finds_nothing() {
    let storage = items_store();
    inmemory_run_admitted_ladder(&storage, &hop(
            1,
            vec![SchemaOperation::DropColumn { table: ITEMS.to_string(), column_name: "source_id".to_string() }],
            vec![source_index(), ab_index()],
        ))
        .expect("drop the indexed column");
    let p = eq("source_id", text("s1"));
    let (rows, evaluated) = query_counted(&storage, &p);
    assert!(rows.is_empty(), "no row holds the dropped column");
    assert_eq!(rows, query_rows(&storage, ITEMS, &scan(&p)));
    assert_eq!(evaluated, 0);
    assert_eq!(all_rows(&storage, ITEMS).len(), 8);
}

#[test]
fn add_index_hop_on_a_populated_table_takes_the_index_path() {
    let storage = items_store();
    let p = eq("note", text("n0"));
    let (before, evaluated) = query_counted(&storage, &p);
    assert_eq!(evaluated, 8, "note is not indexed yet");
    inmemory_run_admitted_ladder(&storage, &hop(1, vec![SchemaOperation::AddIndex(note_index())], vec![source_index(), ab_index(), note_index()]))
        .expect("add an index");
    let (after, evaluated) = query_counted(&storage, &p);
    assert_eq!(after, before, "same rows, same order");
    assert_eq!(evaluated, 4, "the added index answers note: 4 candidates, not 8");
}

#[test]
fn add_index_hop_alone_registers_the_index() {
    // The schema's index list does not name the index: the hop registers it.
    let storage = items_store();
    inmemory_run_admitted_ladder(&storage, &hop(1, vec![SchemaOperation::AddIndex(note_index())], vec![source_index(), ab_index()]))
        .expect("add an index");
    let (_, evaluated) = query_counted(&storage, &eq("note", text("n1")));
    assert_eq!(evaluated, 4);
}

#[test]
fn drop_index_hop_returns_to_the_scan_with_the_same_results() {
    let storage = items_store();
    let p = eq("source_id", text("s1"));
    let (before, evaluated) = query_counted(&storage, &p);
    assert_eq!(evaluated, 2, "indexed before the drop");
    inmemory_run_admitted_ladder(&storage, &hop(1, vec![SchemaOperation::DropIndex { name: SOURCE_IDX.to_string() }], vec![ab_index()]))
        .expect("drop the index");
    let (after, evaluated) = query_counted(&storage, &p);
    assert_eq!(after, before, "same rows, same order");
    assert_eq!(evaluated, 8, "a dropped index is no longer used");
    let (_, evaluated) = query_counted(&storage, &eq("b", text("b2")));
    assert_eq!(evaluated, 2, "the other declared index stays");
}

#[test]
fn failed_hop_does_not_register_its_index() {
    let storage = items_store();
    // AddIndex registers, then AddColumn of a NOT NULL column without a
    // default on a populated table fails the hop: the state is restored.
    let result = inmemory_run_admitted_ladder(&storage, &hop(
        1,
        vec![
            SchemaOperation::AddIndex(note_index()),
            SchemaOperation::AddColumn { table: ITEMS.to_string(), column: ColumnDeclaration::text("required") },
        ],
        vec![source_index(), ab_index(), note_index()],
    ));
    assert!(matches!(result, Err(StorageError::MigrationFailed { .. })), "{result:?}");
    let (_, evaluated) = query_counted(&storage, &eq("note", text("n0")));
    assert_eq!(evaluated, 8, "the failed call registers nothing");
    assert_source_found(&storage, "s1", 2);
}

#[test]
fn declared_index_on_an_absent_table_is_skipped() {
    let ghost = IndexDeclaration::new("idx_ghost", "ghost", vec!["x".to_string()]);
    let storage = items_store_with(items_table(), vec![ghost, source_index()]);
    let rows = storage.row_store();
    assert!(rows.query("ghost", None, &[], None, None).is_err(), "the index creates no table");
    assert_source_found(&storage, "s2", 2);
}

#[test]
fn inmemory_run_admitted_ladder_refuses_without_changes() {
    use super::support::KIT;
    let storage = items_store();
    let before = all_rows(&storage, ITEMS);
    for (kit, version, error) in [
        (KIT, 0, StorageError::SchemaMismatch { expected: 0, actual: 1 }),
        ("other", 2, StorageError::FrozenSchemaRequiresMigration {
            kit_id: "other".into(),
            stored_version: 0,
            declared_version: 2,
        }),
    ] {
        let mut extra = items_table();
        extra.name = "extra".into();
        let target = crate::schema::SchemaDeclaration::new(kit, version, vec![extra, items_table()]);
        assert_eq!(inmemory_run_admitted_ladder(&storage, &target), Err(error), "{kit}");
        assert_eq!(storage.table_exists("extra"), Ok(false));
        assert_eq!(storage.current_schema_version_for(KIT), Ok(1));
        assert_eq!(storage.current_schema_version_for("other"), Ok(0));
        assert_eq!(all_rows(&storage, ITEMS), before);
    }
}

#[test]
fn open_migrate_and_migrate_schema_at_the_declared_version_run_no_index_step() {
    use super::support::KIT;
    use crate::inmemory::InMemoryStorage;
    use crate::schema::{SchemaDeclaration, TableDeclaration};
    type Run = fn(&InMemoryStorage, &SchemaDeclaration) -> Result<(), StorageError>;
    let at_declared_version = || {
        let added = TableDeclaration::new(
            "added",
            vec![ColumnDeclaration::text("id"), ColumnDeclaration::text("tag")],
            vec!["id".to_string()],
        );
        SchemaDeclaration::new(KIT, 1, vec![items_table(), added]).with_indices(vec![
            source_index(),
            ab_index(),
            note_index(),
            IndexDeclaration::new("idx_added_tag", "added", vec!["tag".to_string()]),
        ])
    };
    let rows: [(&str, Run, SchemaDeclaration, usize, i32); 4] = [
        ("open", |s, d| s.open(d), at_declared_version(), 8, 1),
        ("migrate", |s, d| s.migrate(d), at_declared_version(), 8, 1),
        ("migrate_schema", inmemory_run_admitted_ladder, at_declared_version(), 8, 1),
        ("one hop", inmemory_run_admitted_ladder, hop(1, vec![], vec![source_index(), ab_index(), note_index()]), 4, 2),
    ];
    for (case, run, declaration, note_evaluated, version) in rows {
        let storage = items_store();
        assert_eq!(run(&storage, &declaration), Ok(()), "{case}");
        assert_eq!(storage.table_exists("added"), Ok(false), "{case}");
        assert_eq!(query_counted(&storage, &eq("note", text("n0"))).1, note_evaluated, "{case}");
        assert_eq!(storage.current_schema_version_for(KIT), Ok(version), "{case}");
    }
}
