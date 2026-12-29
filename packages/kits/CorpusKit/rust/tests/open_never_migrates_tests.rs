// codechi:test rit
use std::sync::Arc;
use corpus_kit::{attached_component_declarations, attached_declaration, BundleStore, Corpus,
    CorpusContentConfiguration, CorpusContentEngine, CorpusContentSource, CorpusDocumentStore,
    CorpusIndexUnitPolicy, CorpusKitError, CorpusOperatingMode, EmbeddingModelConfig};
use persistence_kit::{inmemory::InMemoryStorage, Storage};
use synapsekit::{VectorRepresentationClaims, VectorStore};
use crate::common::legacy_ledger::*;
use crate::scratch::ScratchDir;
use crate::shared_rows_retained_index::open_sqlite as sqlite;
use crate::common::schema_store::*;

fn assert_upgrade_refusal<T>(result: Result<T, CorpusKitError>, (stored, required): (i32, i32)) {
    assert!(result.is_err(), "an older store was opened");
    if let Err(error) = result {
        assert_eq!(error, CorpusKitError::MigrationRequired { stored, required });
    }
}

#[test]
fn corpus_open_many_creates_then_reopens_the_current_layout() {
    let scratch = ScratchDir::new("open-current");
    let path = current_corpus_store(&scratch);
    assert_eq!(corpus_ledger(&path), expected_corpus_ledger());
    let before = snapshot(&path);
    drop(open_corpus(&path).expect("reopen a current store"));
    assert_eq!(snapshot(&path), before);
}

#[test]
fn every_open_refuses_an_older_store_and_leaves_it_unchanged() {
    let attached = 17;
    let standalone = if cfg!(feature = "standalone-passages") { 21 } else { 20 };
    let rows: [(&str, &str, (i32, i32)); 6] = [
        ("counts-behind", "UPDATE _storagekit_migrations SET version = 3 WHERE kit_id = 'CorpusKitCounts'", (3, 4)),
        ("legacy-vector-id", "UPDATE _storagekit_migrations SET kit_id = 'VectorKit' WHERE kit_id = 'SynapseKit'", (0, 7)),
        (
            "attached-behind",
            "UPDATE _storagekit_migrations SET version = version - 1 WHERE kit_id = 'CorpusKitAttached'",
            (attached - 1, attached),
        ),
        ("bundle-behind", "UPDATE _storagekit_migrations SET version = 4 WHERE kit_id = 'CorpusKit'", (4, 5)),
        (
            "standalone-behind",
            "UPDATE _storagekit_migrations SET version = version - 1 WHERE kit_id = 'CorpusKitStandalone'",
            (standalone - 1, standalone),
        ),
        (
            "documents-behind",
            "UPDATE _storagekit_migrations SET version = 1 WHERE kit_id = 'CorpusKitDocuments'",
            (1, 2),
        ),
    ];
    for (tag, lower, expected) in rows {
        let scratch = ScratchDir::new(tag);
        let path = match tag {
            "attached-behind" => current_store(&scratch, open_attached),
            "standalone-behind" | "documents-behind" => current_store(&scratch, open_standalone),
            _ => current_corpus_store(&scratch),
        };
        run_sql(&path, lower);
        let before = snapshot(&path);
        match tag {
            "attached-behind" => assert_upgrade_refusal(open_attached(&path), expected),
            "standalone-behind" | "documents-behind" => {
                assert_upgrade_refusal(open_standalone(&path), expected)
            }
            "bundle-behind" => {
                assert_upgrade_refusal(BundleStore::open(sqlite(&path)), expected);
                assert_upgrade_refusal(open_corpus(&path), expected);
            }
            _ => assert_upgrade_refusal(open_corpus(&path), expected),
        }
        assert_eq!(snapshot(&path), before, "{tag}: the refused open changed the store");
    }
}

#[test]
fn pre_split_attached_store_refused_unchanged() {
    for (opener, required) in [("engine", 5), ("corpus", 5)] {
        let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
        let legacy = pre_split_attached_declaration();
        storage.migrate(&legacy).expect("legacy attached profile");
        let mut declarations = attached_component_declarations();
        declarations.extend([legacy.clone(), BundleStore::schema_declaration(), VectorStore::schema_declaration()]);
        let snapshot = || declarations.iter().map(|declaration| {
            let ledger = storage.schema_ledger_version_for(&declaration.kit_id).unwrap();
            let tables: Vec<_> = declaration.tables.iter()
                .map(|table| storage.table_exists(&table.name).unwrap()).collect();
            (ledger, tables)
        }).collect::<Vec<_>>();
        let before = snapshot();
        match opener {
            "engine" => {
                let source_storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
                source_storage.migrate(&CorpusDocumentStore::schema_declaration()).unwrap();
                let source = Arc::new(CorpusDocumentStore::new(source_storage)) as Arc<dyn CorpusContentSource>;
                let configuration = CorpusContentConfiguration::new(
                    CorpusOperatingMode::Attached, CorpusIndexUnitPolicy::WholeContent,
                ).unwrap();
                assert_upgrade_refusal(CorpusContentEngine::open(
                    storage.clone(), configuration, source, vec![EmbeddingModelConfig::Deterministic],
                ), (0, required));
            }
            "corpus" => assert_upgrade_refusal(Corpus::open_many(
                storage.clone(), vec![EmbeddingModelConfig::Deterministic],
            ), (0, required)),
            _ => unreachable!(),
        }
        assert_eq!(snapshot(), before, "{opener}: refused open changed ledger or tables");
        storage.open_existing(&legacy).expect("legacy tables remain unchanged");
    }
}

#[test]
fn fresh_store_opens_record_every_component_row() {
    for (tag, profile, profile_version) in [
        ("attached", "CorpusKitAttached", 17),
        ("standalone", "CorpusKitStandalone", if cfg!(feature = "standalone-passages") { 21 } else { 20 }),
    ] {
        let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
        if tag == "attached" {
            let source_storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
            source_storage.migrate(&CorpusDocumentStore::schema_declaration()).unwrap();
            let source = Arc::new(CorpusDocumentStore::new(source_storage)) as Arc<dyn CorpusContentSource>;
            let configuration = CorpusContentConfiguration::new(
                CorpusOperatingMode::Attached, CorpusIndexUnitPolicy::WholeContent,
            ).unwrap();
            drop(CorpusContentEngine::open(
                storage.clone(), configuration, source, vec![EmbeddingModelConfig::Deterministic],
            ).expect("fresh attached open"));
        } else {
            drop(CorpusContentEngine::standalone_on(
                storage.clone(), vec![EmbeddingModelConfig::Deterministic],
            ).expect("fresh standalone open"));
        }
        for (kit, expected) in [
            ("CorpusKitIndexState", 5), ("CorpusKitProviderCoverage", 1),
            ("CorpusKitProviderConfiguration", 1), ("InvertedIndexStore", 1),
            ("CorpusKitBasis", 5), ("CorpusKitCounts", 4),
        ] {
            assert_eq!(version(storage.as_ref(), kit), expected, "{tag}: {kit}");
        }
        if tag == "standalone" {
            for (kit, expected) in [("CorpusKitSyncEngineState", 1), ("CorpusKitDocuments", 2)] {
                assert_eq!(version(storage.as_ref(), kit), expected, "{tag}: {kit}");
            }
            #[cfg(feature = "standalone-passages")]
            assert_eq!(version(storage.as_ref(), "CorpusKitIndexConfiguration"), 1);
        }
        assert_eq!(version(storage.as_ref(), profile), profile_version);
    }
    assert!(attached_declaration().tables.is_empty());
}

#[test]
fn rows_under_both_ids_open_and_are_left_in_place() {
    let (corpus_storage, _corpus_dir) = conflicted_sqlite_estate();
    let _corpus = Corpus::open(
        Arc::clone(&corpus_storage),
        EmbeddingModelConfig::Deterministic,
    )
    .expect("conflicted ledger still opens Corpus");
    assert_eq!(vector_state(corpus_storage.as_ref()), (1, 3));
    assert_eq!(
        version(corpus_storage.as_ref(), VectorStore::FORMER_KIT_IDS[0]),
        VectorStore::schema_declaration().version
    );
    assert_eq!(version(corpus_storage.as_ref(), VectorStore::KIT_ID), VectorStore::schema_declaration().version);

    let (engine_storage, _engine_dir) = conflicted_sqlite_estate();
    let store = Arc::new(CorpusDocumentStore::new(Arc::clone(&engine_storage)));
    let _engine = CorpusContentEngine::open(
        Arc::clone(&engine_storage),
        standalone_config(),
        store as Arc<dyn CorpusContentSource>,
        vec![EmbeddingModelConfig::Deterministic],
    )
    .expect("conflicted ledger still opens CorpusContentEngine");
    assert_eq!(vector_state(engine_storage.as_ref()), (1, 3));
    assert_eq!(
        version(engine_storage.as_ref(), VectorStore::FORMER_KIT_IDS[0]),
        VectorStore::schema_declaration().version
    );
    assert_eq!(version(engine_storage.as_ref(), VectorStore::KIT_ID), VectorStore::schema_declaration().version);
    assert_eq!(
        version(
            engine_storage.as_ref(),
            VectorRepresentationClaims::FORMER_KIT_IDS[0]
        ),
        1
    );
    assert_eq!(
        version(engine_storage.as_ref(), VectorRepresentationClaims::KIT_ID),
        1
    );
}
