#[path = "../shared_content_migration_tests/support.rs"]
mod support;
#[path = "../shared_content_migration_tests/legacy_layout.rs"]
mod legacy_layout;
#[path = "../shared_content_migration_tests/legacy_estate.rs"]
mod legacy_estate;

use corpus_kit::EmbeddingModelConfig;
use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion, MigrationRequiredCause};
use genius_locus_kit_migrations::{MigrationChainError, MigrationChainExt};
use legacy_estate::{make_legacy_estate, LegacyEstate};
use rusqlite::Connection;
use std::sync::Arc;
use support::{stamp_format, NOW};

fn layoutless_estate() -> (LegacyEstate, Connection) {
    let estate = make_legacy_estate(&["historical drawer"], false, false);
    stamp_format(&estate.storage, EstateFormatVersion::V1_0);
    let db = Connection::open(&estate.path).unwrap();
    db.execute(
        "DELETE FROM _storagekit_migrations WHERE kit_id = ?1",
        ["persistence-kit-layout"],
    ).unwrap();
    (estate, db)
}

fn layout_row_count(db: &Connection) -> i64 {
    db.query_row(
        "SELECT COUNT(*) FROM _storagekit_migrations WHERE kit_id = ?1",
        ["persistence-kit-layout"],
        |row| row.get(0),
    ).unwrap()
}

#[test]
fn upgrade_storage_refuses_a_missing_storage_layout_unchanged() {
    let (estate, db) = layoutless_estate();
    assert_eq!(layout_row_count(&db), 0);
    let token = persistence_kit_schema_migrations::mint_schema_upgrade_admission();
    let storage = estate.coord.migration_storage(&estate.handle).unwrap();
    assert!(matches!(
        genius_locus_kit_migrations::upgrade_storage(&storage, Some(&token)),
        Err(MigrationChainError::MigrationRequired {
            cause: MigrationRequiredCause::StorageLayout { stored: 0, required: 1 },
        }),
    ));
    assert_eq!(layout_row_count(&db), 0);
}

#[test]
fn run_migration_chain() {
    let (mut estate, db) = layoutless_estate();
    assert_eq!(layout_row_count(&db), 0);
    assert!(matches!(
        estate.coord.run_migration_chain(&estate.handle, NOW, vec![EmbeddingModelConfig::Deterministic]),
        Err(MigrationChainError::MigrationRequired {
            cause: MigrationRequiredCause::StorageLayout { stored: 0, required: 1 },
        }),
    ));
    assert_eq!(layout_row_count(&db), 0);
}

#[test]
fn upgrade_estate_reaches_current_and_online_admits_it() {
    let mut estate = make_legacy_estate(&["historical drawer"], false, false);
    stamp_format(&estate.storage, EstateFormatVersion::V1_0);
    let token = persistence_kit_schema_migrations::mint_schema_upgrade_admission();
    estate.coord.upgrade_estate(&estate.handle, Some(&token), &crate::upgrade_queue::upgrade_queue(), NOW, vec![corpus_kit::EmbeddingModelConfig::Deterministic]).unwrap();
    assert_eq!(EstateFormatStore::new(Arc::clone(&estate.storage)).read_if_present(), Ok(Some(EstateFormatVersion::CURRENT)));
    assert_eq!(estate.coord.run_migration_chain(&estate.handle, NOW, vec![EmbeddingModelConfig::Deterministic]),
        Ok(genius_locus_kit_migrations::MigrationChainReport::default()));
}

#[test]
fn corpus_v3_store_converts_through_upgrade() {
    let mut estate = make_legacy_estate(&["historical drawer"], false, false);
    stamp_format(&estate.storage, EstateFormatVersion::V1_18);
    assert_eq!(estate.storage.current_schema_version_for("CorpusKit").unwrap(), 3);
    let token = persistence_kit_schema_migrations::mint_schema_upgrade_admission();
    let admitted = genius_locus_kit_migrations::upgrade_storage(&estate.storage, Some(&token)).unwrap();
    estate.coord.continue_upgrade(
        &estate.handle, admitted, Some(&token), &crate::upgrade_queue::upgrade_queue(), NOW, vec![EmbeddingModelConfig::Deterministic],
    ).unwrap();
    assert_eq!(estate.storage.current_schema_version_for("CorpusKit").unwrap(), 5);
    let corpus = corpus_kit::Corpus::open(Arc::clone(&estate.storage), EmbeddingModelConfig::Deterministic).unwrap();
    assert_eq!(corpus.count().unwrap(), 1);
}

#[test]
fn upgrade_estate_refuses_a_missing_storage_layout() {
    let (mut estate, db) = layoutless_estate();
    let token = persistence_kit_schema_migrations::mint_schema_upgrade_admission();
    assert!(matches!(
        estate.coord.upgrade_estate(&estate.handle, Some(&token), &crate::upgrade_queue::upgrade_queue(), NOW, vec![EmbeddingModelConfig::Deterministic]),
        Err(MigrationChainError::MigrationRequired {
            cause: MigrationRequiredCause::StorageLayout { stored: 0, required: 1 },
        }),
    ));
    assert_eq!(layout_row_count(&db), 0);
}
