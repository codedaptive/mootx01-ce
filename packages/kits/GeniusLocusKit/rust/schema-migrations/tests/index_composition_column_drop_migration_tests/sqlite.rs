// codechi:test rit
//! The capsule on a SQLite estate: the column is physically gone and the row survives.

// Per-test scratch directories removed on drop, pass or panic.
use crate::scratch;

use std::sync::Arc;

use corpus_kit::index_state_store::CorpusIndexStateStore;
use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use genius_locus_kit::EstateCoordinator;
use genius_locus_kit_migrations::IndexCompositionColumnDropMigrationExt;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::Storage;

use super::support::{assert_row_intact_without_column, checkpoint_row, read_stamp, seed_checkpoint_table, NOW};

// ---------------------------------------------------------------------------
// §5 SQLite: the column is physically gone and the row survives
// ---------------------------------------------------------------------------

#[test]
fn sqlite_estate_loses_the_column_and_keeps_the_row() {
    use locus_kit::drawer_store_sqlite::SqliteDrawerStore;

    // The estate's directory goes when the test ends, pass or panic.
    let dir = scratch::ScratchDir::new("mig16");
    let path = dir.join("estate.sqlite");
    let store = Arc::new(
        SqliteDrawerStore::from_path(&path.to_string_lossy(), NOW, None, 5.0)
            .expect("SqliteDrawerStore::from_path"),
    );
    let storage: Arc<dyn Storage> = store.storage().expect("storage");
    seed_checkpoint_table(&storage, false);
    EstateFormatStore::new(Arc::clone(&storage))
        .stamp(EstateFormatVersion::V1_5, NOW)
        .expect("stamp");
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .open(
            Arc::clone(&store) as Arc<dyn DrawerStore>,
            OwnerCredentials::new("mig16-test-owner"),
            0,
            100,
        )
        .expect("EstateCoordinator::open");

    let columns_before = sqlite_columns(&path);
    assert!(columns_before.iter().any(|c| c == "composition_policy"));

    coord
        .run_index_composition_column_drop_migration(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW)
        .expect("migration must succeed on a SQLite estate");

    let columns_after = sqlite_columns(&path);
    assert!(
        !columns_after.iter().any(|c| c == "composition_policy"),
        "column must be dropped: {columns_after:?}"
    );
    assert_row_intact_without_column(&checkpoint_row(&storage));
    assert_eq!(read_stamp(&storage), EstateFormatVersion::V1_6);

    // A second replay of the ladder is a no-op: DropColumn on an absent
    // column does not error (the AddColumn rule in reverse).
    storage
        .migrate(&CorpusIndexStateStore::schema_declaration())
        .expect("second ladder replay");
    coord
        .run_index_composition_column_drop_migration(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW)
        .expect("second capsule run");
    assert_row_intact_without_column(&checkpoint_row(&storage));
}

/// The column names of corpus_index_state, read through a separate
/// connection so the assertion does not depend on the kit's own row reads.
fn sqlite_columns(path: &std::path::Path) -> Vec<String> {
    let conn = persistence_kit::encryption::sqlite_open_v2(path, rusqlite::OpenFlags::default())
        .expect("SQLite initialisation refused")
        .expect("open sqlite");
    let mut stmt = conn
        .prepare("PRAGMA table_info(\"corpus_index_state\")")
        .expect("pragma");
    let names = stmt
        .query_map([], |row| row.get::<_, String>(1))
        .expect("query")
        .collect::<Result<Vec<_>, _>>()
        .expect("collect");
    names
}
