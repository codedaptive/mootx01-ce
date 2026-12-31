#[path = "shared_content_migration_tests/support.rs"]
mod support;

use std::sync::Arc;

use corpus_kit::EmbeddingModelConfig;
use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use genius_locus_kit::matrix::MatrixRecordStore;
use genius_locus_kit_migrations::MigrationChainExt;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use persistence_kit::{SchemaDeclaration, StorageError};
use rusqlite::{types::Value, Connection};

use crate::scratch::ScratchDir;

const MATRIX: &str = "GeniusLocusKitMatrixRecords";
const NOW: i64 = 1_790_500_000_000;

fn fixture(format: EstateFormatVersion) -> (ScratchDir, std::path::PathBuf) {
    let scratch = ScratchDir::new("matrix-component-restart");
    let path = scratch.join("estate.sqlite");
    {
        let store = SqliteDrawerStore::from_path(path.to_str().unwrap(), NOW, None, 5.0).unwrap();
        let storage = store.storage().unwrap();
        storage.migrate(&MatrixRecordStore::schema_declaration()).unwrap();
        storage.migrate(&SchemaDeclaration::new("GeniusLocusKit", 60, vec![])).unwrap();
        EstateFormatStore::new(Arc::clone(&storage)).stamp(format, NOW).unwrap();
    }
    let db = Connection::open(&path).unwrap();
    db.execute_batch("\
        DELETE FROM _storagekit_migrations WHERE kit_id = 'GeniusLocusKitMatrixRecords';
        INSERT INTO matrix_state VALUES ('estate', 'gen', 'ready', 7, 'kept', NULL);
        INSERT INTO matrix_generations VALUES ('estate', 'gen', 'ready', 1, 2, 3, 4, 5, 6, 7, 8, 9, '2026-01-01T00:00:00Z', NULL);
        INSERT INTO matrix_cells VALUES ('estate', 'gen', 'cell', 'F', 'subject', 'text', 'alpha', 'predicate', 'text', 'beta', 2, 3, 0.5, NULL);
        INSERT INTO matrix_calibration VALUES ('estate', 'model', 4, 5, 0.75, 123.5, NULL);").unwrap();
    drop(db);
    (scratch, path)
}

fn rows(db: &Connection, table: &str) -> Vec<Vec<Value>> {
    let mut statement = db.prepare(&format!("SELECT * FROM {table} ORDER BY 1, 2")).unwrap();
    let count = statement.column_count();
    statement.query_map([], |row| (0..count).map(|i| row.get(i)).collect())
        .unwrap().map(Result::unwrap).collect()
}

fn matrix_rows(db: &Connection) -> Vec<Vec<Vec<Value>>> {
    ["matrix_state", "matrix_generations", "matrix_cells", "matrix_calibration"]
        .iter().map(|table| rows(db, table)).collect()
}

#[test]
fn interrupted_composite_matrix_is_admitted_without_losing_rows() {
    let (_scratch, path) = fixture(EstateFormatVersion::V1_19);
    let db = Connection::open(&path).unwrap();
    db.execute_batch("ALTER TABLE matrix_cells ADD COLUMN extra_payload TEXT;\
        UPDATE matrix_cells SET extra_payload = 'preserved';").unwrap();
    let before = matrix_rows(&db);
    assert!(before.iter().all(|rows| rows.len() == 1));
    assert_eq!(before[2][0].last(), Some(&Value::Text("preserved".into())));
    let (mut coord, handle, storage) = support::reopen_sqlite_estate(&path);
    assert_eq!(storage.current_schema_version_for(MATRIX).unwrap(), 0);
    assert_eq!(storage.current_schema_version_for("GeniusLocusKit").unwrap(), 60);
    assert_eq!(storage.open_existing(&MatrixRecordStore::schema_declaration()),
        Err(StorageError::FrozenSchemaRequiresMigration {
            kit_id: MATRIX.into(), stored_version: 0, declared_version: 2,
        }));
    let token = persistence_kit_schema_migrations::mint_schema_upgrade_admission();
    for _ in 0..2 {
        let result = coord.upgrade_estate(&handle, Some(&token), &crate::upgrade_queue::upgrade_queue(), NOW,
            vec![EmbeddingModelConfig::Deterministic]);
        assert!(result.is_ok(), "admitted upgrade failed: {result:?}");
        assert_eq!(storage.current_schema_version_for(MATRIX).unwrap(), 2);
        assert_eq!(storage.current_schema_version_for("GeniusLocusKit").unwrap(), 60);
        assert_eq!(EstateFormatStore::new(Arc::clone(&storage)).read_if_present().unwrap(), Some(EstateFormatVersion::V1_19));
        assert_eq!(matrix_rows(&db), before);
    }
}

macro_rules! invalid_layout {
    ($name:ident, $table:literal, $sql:literal) => {
        #[test]
        fn $name() {
            let (_scratch, path) = fixture(EstateFormatVersion::V1_16);
            let db = Connection::open(&path).unwrap();
            db.execute_batch($sql).unwrap();
            let cells = rows(&db, "matrix_cells");
            let calibration = rows(&db, "matrix_calibration");
            assert_eq!(cells.len(), 1);
            assert_eq!(calibration.len(), 1);
            let (mut coord, handle, storage) = support::reopen_sqlite_estate(&path);
            assert!(!storage.table_exists("grants").unwrap());
            assert_eq!(storage.current_schema_version_for("GeniusLocusKit.grants").unwrap(), 0);
            let token = persistence_kit_schema_migrations::mint_schema_upgrade_admission();
            let result = coord.upgrade_estate(&handle, Some(&token), &crate::upgrade_queue::upgrade_queue(), NOW,
                vec![EmbeddingModelConfig::Deterministic]);
            let error = result.expect_err("an incomplete matrix layout must be refused");
            assert!(error.to_string().contains(concat!("frozen schema is incomplete: ", $table)),
                "unexpected refusal: {error}");
            assert_eq!(storage.current_schema_version_for(MATRIX).unwrap(), 0);
            assert_eq!(storage.current_schema_version_for("GeniusLocusKit").unwrap(), 60);
            assert_eq!(EstateFormatStore::new(Arc::clone(&storage)).read_if_present().unwrap(), Some(EstateFormatVersion::V1_16));
            assert!(!storage.table_exists("grants").unwrap());
            assert_eq!(storage.current_schema_version_for("GeniusLocusKit.grants").unwrap(), 0);
            assert_eq!(rows(&db, "matrix_cells"), cells);
            assert_eq!(rows(&db, "matrix_calibration"), calibration);
        }
    };
}

invalid_layout!(partial_matrix_layout_is_refused, "matrix_generations", "DROP TABLE matrix_generations;");
invalid_layout!(malformed_matrix_layout_is_refused, "matrix_calibration", "\
    ALTER TABLE matrix_calibration RENAME TO matrix_calibration_original;
    CREATE TABLE matrix_calibration (
        estate_id TEXT NOT NULL, model_id TEXT NOT NULL, bucket INTEGER NOT NULL,
        count INTEGER NOT NULL, success_rate TEXT NOT NULL, updated_seconds REAL, ext BLOB,
        PRIMARY KEY (estate_id, model_id, bucket)
    );
    INSERT INTO matrix_calibration SELECT * FROM matrix_calibration_original;
    DROP TABLE matrix_calibration_original;");
