use crate::shared_rows_retained_index::open_sqlite;
use crate::support::{migrate_attached_profile, migrate_standalone_profile, raw, snapshot, version};
use crate::scratch::ScratchDir;
use crate::upgrade_support::upgrade;
use corpus_kit::{Corpus, CorpusContentConfiguration, CorpusContentEngine, CorpusContentSource,
    CorpusDocumentStore, CorpusIndexUnitPolicy, CorpusKitError, CorpusOperatingMode, EmbeddingModelConfig,
    InvertedIndexStore};
use corpus_kit_schema_migrations::legacy_profiles::{legacy_attached_profile, legacy_standalone_profile};
use corpus_kit_schema_migrations::CorpusSchemaUpgradeError;
use persistence_kit::{inmemory::InMemoryStorage, Storage};
use std::sync::Arc;
use uuid::Uuid;

#[test]
fn pre_split_stamp_checks_component_tables() {
    let mut failed = Vec::new();
    for (case, dropped) in [
        ("all", None),
        ("none", Some("corpus_provider_coverage")),
        ("some", Some("corpus_bitmap_generation")),
    ] {
        // Run every row even if an earlier row fails, and report each failed case.
        let outcome = std::panic::catch_unwind(|| {
            let scratch = ScratchDir::new(case);
            let path = scratch.file("estate.sqlite3");
            let storage = open_sqlite(&path);
            storage.migrate(&legacy_attached_profile()).unwrap();
            if let Some(table) = dropped {
                raw(&path).execute(&format!("DROP TABLE {table}"), []).unwrap();
            }
            let ledger = snapshot(&path).0;
            let result = upgrade(Arc::clone(&storage));
            if case == "some" {
                assert!(matches!(result, Err(CorpusSchemaUpgradeError::Corpus(
                    CorpusKitError::MigrationRequired { stored: 0, required: 5 }
                ))), "{case}: {result:?}");
                assert_eq!(snapshot(&path).0, ledger, "{case}: ledger changed");
                return;
            }
            assert!(result.is_ok(), "{case}: {result:?}");
            for (kit, expected, tables) in [
                ("CorpusKitIndexState", 5, &["corpus_index_state", "corpus_bitmap_generation"][..]),
                ("CorpusKitProviderCoverage", 1, &["corpus_provider_coverage"][..]),
            ] {
                assert_eq!(version(storage.as_ref(), kit), expected, "{case}: {kit}");
                for table in tables {
                    assert!(storage.table_exists(table).unwrap(), "{case}: {table}");
                }
            }
        });
        if outcome.is_err() {
            failed.push(case);
        }
    }
    assert!(failed.is_empty(), "failed cases: {failed:?}");
}

#[test]
fn pre_split_profiles_upgrade_components() {
    let standalone = if cfg!(feature = "standalone-passages") { [(18, 21), (20, 21), (21, 21)] } else { [(17, 20), (19, 20), (20, 20)] };
    for (profile, stamp, current, before_index) in [
        ("attached", 15, 17, true), ("attached", 16, 17, false), ("attached", 17, 17, false),
        ("standalone", standalone[0].0, standalone[0].1, true),
        ("standalone", standalone[1].0, standalone[1].1, false),
        ("standalone", standalone[2].0, standalone[2].1, false),
    ] {
        let scratch = ScratchDir::new(profile);
        let path = scratch.file("estate.sqlite3");
        let storage = open_sqlite(&path);
        let mut legacy = if profile == "attached" {
            legacy_attached_profile()
        } else {
            legacy_standalone_profile(false)
        };
        legacy.version = stamp;
        legacy.migrations.clear();
        if stamp < current {
            legacy.tables.retain(|table| table.name != "corpus_provider_basis_meta");
        }
        if before_index {
            legacy.indices.retain(|index| index.name != "idx_corpus_index_state_shared_rows_retained");
        }
        storage.migrate(&legacy).unwrap();
        let components = if profile == "attached" {
            corpus_kit::attached_component_declarations()
        } else {
            corpus_kit::standalone_component_declarations()
        };
        for component in &components {
            assert_eq!(version(storage.as_ref(), &component.kit_id), 0, "{profile} {stamp}: {}", component.kit_id);
        }
        upgrade(Arc::clone(&storage)).unwrap();
        for component in &components {
            assert_eq!(version(storage.as_ref(), &component.kit_id), component.version, "{profile} {stamp}: {}", component.kit_id);
        }
        assert_eq!(version(storage.as_ref(), &legacy.kit_id), components.iter().map(|component| component.version).sum::<i32>());

        let fresh = ScratchDir::new("fresh-profile");
        let fresh_path = fresh.file("estate.sqlite3");
        let fresh_storage = open_sqlite(&fresh_path);
        if profile == "attached" {
            migrate_attached_profile(fresh_storage.as_ref());
        } else {
            migrate_standalone_profile(fresh_storage.as_ref(), false);
        }
        let schema = |path: &str| {
            let db = raw(path);
            let mut query = db.prepare("SELECT type, name, tbl_name FROM sqlite_master WHERE type IN ('table', 'index') ORDER BY type, name").unwrap();
            query.query_map([], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?, row.get::<_, String>(2)?)))
                .unwrap().collect::<Result<Vec<_>, _>>().unwrap()
        };
        assert_eq!(schema(&path), schema(&fresh_path), "{profile} {stamp}");
        let before = snapshot(&path);
        upgrade(Arc::clone(&storage)).unwrap();
        assert_eq!(snapshot(&path), before, "second upgrade: {profile} {stamp}");
        drop(Corpus::open(Arc::clone(&storage), EmbeddingModelConfig::Deterministic).unwrap());
        drop(InvertedIndexStore::open_for_storage(&storage).unwrap());
        let source_storage: Arc<dyn Storage> = if profile == "attached" {
            let source: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
            source.migrate(&CorpusDocumentStore::schema_declaration()).unwrap();
            source
        } else {
            Arc::clone(&storage)
        };
        let source = Arc::new(CorpusDocumentStore::new(source_storage)) as Arc<dyn CorpusContentSource>;
        let mode = if profile == "attached" { CorpusOperatingMode::Attached } else { CorpusOperatingMode::Standalone };
        let config = CorpusContentConfiguration::new(mode, CorpusIndexUnitPolicy::WholeContent).unwrap();
        drop(CorpusContentEngine::open(Arc::clone(&storage), config, source, vec![EmbeddingModelConfig::Deterministic]).unwrap());
    }
}
