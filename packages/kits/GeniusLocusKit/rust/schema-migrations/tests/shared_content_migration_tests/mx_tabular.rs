// codechi:test rit
//! A tabular dataset's backing table and its handle survive the migration, reclaim and reopen.
//! Past 150 lines: one 103-line test and its 79-line `ddl` helper, which only it uses, moved whole.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

use corpus_kit_providers::default_ensemble;
use genius_locus_kit::EstateCoordinator;
use genius_locus_kit_migrations::SharedContentMigrationExt;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::database_inventory::canonical_row_encoding;
use persistence_kit::dataset_store::{
    dataset_index_name, dataset_table_name, DatasetIndexDeclaration, DatasetSchema,
};
use persistence_kit::predicate::OrderClause;
use persistence_kit::schema::ColumnDeclaration;
use persistence_kit::{Column, TypedValue};

use super::legacy_estate::make_legacy_estate;
use super::support::NOW;

#[test]
// slow: dataset rows, stats, signatures and DDL are compared across a SQLite rebuild, physical reclaim and reopen.
fn mx_tabular_backing_table_and_handle_survive_migration_reclaim_and_reopen() {
    use genius_locus_kit::dataset_signatures::compute_dataset_signatures;
    use locus_kit::dataset_handle::{DatasetColumnSummary, DatasetHandleContent};

    let mut est = make_legacy_estate(&["ordinary drawer beside a protected dataset"], false, true);
    let dataset_id = uuid::Uuid::new_v4();
    let table_name = dataset_table_name(dataset_id);
    let index_name = dataset_index_name(dataset_id, "label");
    let dataset_store = est.storage.dataset_store().expect("dataset store");
    let schema = DatasetSchema {
        columns: vec![
            ColumnDeclaration::int("id"),
            ColumnDeclaration::text("label"),
            ColumnDeclaration::float("score").nullable(),
            ColumnDeclaration::text("note").nullable(),
        ],
        primary_key_column: Some("id".into()),
    };
    dataset_store
        .create_dataset(
            dataset_id,
            &schema,
            &[DatasetIndexDeclaration {
                column: "label".into(),
                unique: false,
            }],
        )
        .expect("create dataset");
    let mut row2 = BTreeMap::new();
    row2.insert("id".into(), TypedValue::Int(2));
    row2.insert("label".into(), TypedValue::Text("beta".into()));
    row2.insert("score".into(), TypedValue::Float(2.5));
    row2.insert("note".into(), TypedValue::Null);
    let mut row1 = BTreeMap::new();
    row1.insert("id".into(), TypedValue::Int(1));
    row1.insert("label".into(), TypedValue::Text("alpha".into()));
    row1.insert("score".into(), TypedValue::Float(1.25));
    row1.insert("note".into(), TypedValue::Text("kept".into()));
    dataset_store
        .append_rows(dataset_id, &[row2, row1])
        .expect("append dataset rows");

    let estate = est.coord.estate_for(&est.handle).unwrap().clone();
    let summaries = vec![
        DatasetColumnSummary {
            name: "id".into(),
            data_type: "INTEGER".into(),
        },
        DatasetColumnSummary {
            name: "label".into(),
            data_type: "TEXT".into(),
        },
        DatasetColumnSummary {
            name: "score".into(),
            data_type: "REAL".into(),
        },
        DatasetColumnSummary {
            name: "note".into(),
            data_type: "TEXT".into(),
        },
    ];
    let handle = estate
        .capture_dataset_handle(
            dataset_id,
            summaries.clone(),
            2,
            "migration preservation fixture",
            None,
            "datasets",
            "SharedContentMigrationTests",
            0,
            "004",
            NOW,
        )
        .expect("capture dataset handle");
    let order = [OrderClause::ascending(Column::new("", "id"))];
    let rows_before = dataset_store
        .query_rows(dataset_id, None, &order, None, None, None)
        .expect("rows before");
    let row_snapshot = |rows: &[persistence_kit::StorageRow]| -> Vec<String> {
        let excluded = BTreeSet::new();
        rows.iter()
            .map(|row| canonical_row_encoding(row, &excluded))
            .collect()
    };
    let rows_before_snapshot = row_snapshot(&rows_before);
    let mut stats_before = HashMap::new();
    for column in &summaries {
        stats_before.insert(
            column.name.clone(),
            dataset_store
                .column_stats(dataset_id, &column.name)
                .expect("stats before"),
        );
    }
    let signed =
        compute_dataset_signatures(&estate, &handle.id, &summaries, &stats_before, &rows_before, NOW)
            .expect("dataset signatures");
    let handle_json_before = signed.content.clone();
    let decoded = DatasetHandleContent::decode(&handle_json_before).expect("decode handle");
    assert!(decoded.table_signature.is_some());
    assert_eq!(decoded.column_signatures.as_ref().map(|m| m.len()), Some(4));

    fn ddl(path: &std::path::Path, table: &str, index: &str) -> Vec<(String, String, String)> {
        let conn = persistence_kit::encryption::sqlite_open_v2(path, rusqlite::OpenFlags::default())
            .expect("SQLite initialisation refused")
            .expect("open ddl connection");
        let mut statement = conn
            .prepare(
                "SELECT type, name, sql FROM sqlite_master \
                 WHERE name = ?1 OR name = ?2 ORDER BY name",
            )
            .expect("prepare ddl query");
        statement
            .query_map([table, index], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(2)?))
            })
            .expect("query ddl")
            .collect::<Result<Vec<_>, _>>()
            .expect("collect ddl")
    }
    let ddl_before = ddl(&est.path, &table_name, &index_name);
    assert_eq!(ddl_before.len(), 2);

    est.coord
        .run_shared_content_migration(&est.handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW, default_ensemble())
        .expect("migration");
    est.coord
        .complete_shared_content_reclaim(&est.handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW)
        .expect("reclaim");
    let dataset_vectors = est
        .storage
        .row_store()
        .query(
            "vectors",
            Some(&persistence_kit::StoragePredicate::Eq(
                Column::new("vectors", "item_id"),
                TypedValue::Text(handle.id.clone()),
            )),
            &[],
            None,
            None,
        )
        .expect("dataset vectors");
    assert!(
        dataset_vectors.is_empty(),
        "dataset handle JSON must never be vectorized"
    );

    let reopened_store: Arc<dyn DrawerStore> = Arc::new(
        SqliteDrawerStore::from_path(est.path.to_string_lossy().as_ref(), NOW, None, 5.0)
            .expect("reopen drawer store"),
    );
    let reopened_storage = reopened_store.storage().expect("reopened storage");
    let reopened_dataset = reopened_storage
        .dataset_store()
        .expect("reopened dataset store");
    let rows_after = reopened_dataset
        .query_rows(dataset_id, None, &order, None, None, None)
        .expect("rows after");
    assert_eq!(row_snapshot(&rows_after), rows_before_snapshot);
    for column in &summaries {
        assert_eq!(
            reopened_dataset
                .column_stats(dataset_id, &column.name)
                .expect("stats after"),
            stats_before[&column.name],
        );
    }
    assert_eq!(ddl(&est.path, &table_name, &index_name), ddl_before);
    let mut reopened_coord = EstateCoordinator::new();
    let reopened_handle = reopened_coord
        .open(reopened_store, OwnerCredentials::new("scm-owner"), 0, 100)
        .expect("reopen estate");
    let reopened_drawer = reopened_coord
        .estate_for(&reopened_handle)
        .unwrap()
        .drawer_by_id(&handle.id)
        .expect("read handle")
        .expect("handle exists");
    assert_eq!(reopened_drawer.content, handle_json_before);
}
