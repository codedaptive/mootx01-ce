//! Joins the real CorpusContentEngine writers, claims and SQLite vector rows (S-505).
//! Swift twin: LaneOneWriterSQLiteTests, including the standalone-passages branch.
extern crate sqlcipher;

use std::sync::Arc;
use corpus_kit::{CorpusContentChange, CorpusContentConfiguration, CorpusContentEngine,
    CorpusContentSource, CorpusContentStore, CorpusDocumentStore, CorpusIndexUnitPolicy,
    CorpusOperatingMode, ContentIndexJob, EmbeddingModelConfig};
use corpus_kit_providers::RandomIndexingProvider;
use persistence_kit::{BackendConfiguration, Column, EstateConfiguration, SqliteStorage,
    Storage, StoragePredicate, TypedValue};
use synapsekit::{VectorRepresentationClaims, VectorRepresentationKey};

const NOW: i64 = 1_700_000_000_000;
const MODEL: &str = "random-indexing-v1";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Writer {
    Batch, WholeDrain, Direct, Backfill, Reconcile, Recompose,
    #[cfg(feature = "standalone-passages")]
    PassageDrain,
}

fn lane_one() -> VectorRepresentationKey {
    VectorRepresentationKey::new(MODEL, "1.1.0", 1)
}
fn float_rows() -> StoragePredicate {
    StoragePredicate::And(vec![
        StoragePredicate::Eq(Column::new("vectors", "model_id"), TypedValue::Text(MODEL.into())),
        StoragePredicate::Eq(Column::new("vectors", "vector_index"), TypedValue::Int(1)),
    ])
}
fn model_coverage() -> StoragePredicate {
    StoragePredicate::Eq(Column::new("corpus_provider_coverage", "model_id"), TypedValue::Text(MODEL.into()))
}
fn models(released: bool) -> Vec<EmbeddingModelConfig> {
    if released {
        vec![EmbeddingModelConfig::RandomIndexing { provider: Box::new(RandomIndexingProvider::new()) }]
    } else {
        vec![EmbeddingModelConfig::Deterministic]
    }
}

struct Fixture {
    storage: Arc<dyn Storage>,
    source: Arc<CorpusDocumentStore>,
    engine: Arc<CorpusContentEngine>,
}

fn make_fixture(storage: Arc<dyn Storage>, writer: Writer, released: bool) -> Fixture {
    let policy = {
        #[cfg(feature = "standalone-passages")]
        if writer == Writer::PassageDrain {
            CorpusIndexUnitPolicy::TokenWindows { window_tokens: 4, overlap_tokens: 1 }
        } else { CorpusIndexUnitPolicy::WholeContent }
        #[cfg(not(feature = "standalone-passages"))]
        { CorpusIndexUnitPolicy::WholeContent }
    };
    let configuration = CorpusContentConfiguration::new(CorpusOperatingMode::Standalone, policy).expect("configuration");
    let source = Arc::new(CorpusDocumentStore::new(Arc::clone(&storage)));
    let open = |models| Arc::new(CorpusContentEngine::open(
        Arc::clone(&storage), configuration, Arc::clone(&source) as Arc<dyn CorpusContentSource>, models,
    ).expect("open real SQLite engine"));
    let mut engine = open(models(released));
    source.put("harbour ferry and tide", "seed-a", NOW).expect("seed a");
    source.put("copper lantern and harbour", "seed-b", NOW).expect("seed b");
    engine.reindex(NOW).expect("index seed records");
    let claims = VectorRepresentationClaims::new(Arc::clone(&storage));
    if released {
        assert!(claims.claims(corpus_kit::CLAIMS_CONSUMER).expect("claims").contains(&lane_one()));
        assert!(storage.row_store().count("vectors", Some(&float_rows())).expect("seed float rows") > 0,
            "release a lane that really held float rows");
        assert_eq!(storage.row_store().count("corpus_provider_coverage", Some(&model_coverage())).expect("seed coverage"), 2);
        claims.release_claim(corpus_kit::CLAIMS_CONSUMER, &lane_one()).expect("release lane one");
        storage.row_store().delete("vectors", &float_rows()).expect("remove released float rows");
        if writer == Writer::Backfill || writer == Writer::Reconcile {
            let missing = StoragePredicate::And(vec![model_coverage(),
                StoragePredicate::Eq(Column::new("corpus_provider_coverage", "content_id"), TypedValue::Text("seed-a".into()))]);
            assert_eq!(storage.row_store().delete("corpus_provider_coverage", &missing).expect("remove one coverage row"), 1);
        }
        if writer == Writer::Reconcile {
            let mut providers = models(true);
            providers.push(EmbeddingModelConfig::Deterministic);
            engine = open(providers);
        }
    } else {
        let mut providers = models(false);
        providers.push(EmbeddingModelConfig::RandomIndexing { provider: Box::new(RandomIndexingProvider::new()) });
        engine = open(providers);
        engine.train_trainable_slots(NOW, false).expect("train new provider without coverage");
        assert_eq!(storage.row_store().count("corpus_provider_coverage", Some(&model_coverage())).expect("new provider coverage"), 0);
    }
    assert!(!claims.claims(corpus_kit::CLAIMS_CONSUMER).expect("claims before writer").contains(&lane_one()));
    assert_eq!(storage.row_store().count("vectors", Some(&float_rows())).expect("float rows before writer"), 0);
    Fixture { storage, source, engine }
}

fn drain(fixture: &Fixture) {
    let record = fixture.source.put("harbour ferry and lantern beside the copper quay", "writer-new", NOW).expect("queued record");
    let job = ContentIndexJob::from_change(&CorpusContentChange::Upsert {
        id: record.id, revision: record.revision, digest: record.digest,
    }, Some("writer-cursor".into()));
    fixture.engine.enqueue_change(&job, NOW).expect("enqueue real job");
    // SQLite's mounted worker owns the drain lease. A second manual drainer
    // can race its orphan-reclaim step, so use the public completion barrier.
    // Its no-progress window bounds a broken queue, not a performance outcome.
    let completed = fixture.engine.await_ingest_drain();
    fixture.engine.drop_ingest_queue();
    completed.expect("the real worker drains and commits the queued record");
    assert!(fixture.engine.indexed_content_ids().expect("indexed ids").contains(&"writer-new".to_owned()));
}

fn exercise(writer: Writer, fixture: &Fixture) {
    match writer {
        Writer::Batch => {
            fixture.source.put("harbour ferry and lantern", "writer-new", NOW).expect("new batch record");
            fixture.engine.reindex(NOW).expect("batch writer");
            assert!(fixture.engine.indexed_content_ids().expect("indexed ids").contains(&"writer-new".to_owned()));
        }
        Writer::Direct => {
            fixture.source.put("harbour ferry and lantern", "writer-new", NOW).expect("new direct record");
            fixture.engine.index_content("writer-new", NOW).expect("direct writer");
            assert!(fixture.engine.indexed_content_ids().expect("indexed ids").contains(&"writer-new".to_owned()));
        }
        Writer::WholeDrain => drain(fixture),
        #[cfg(feature = "standalone-passages")]
        Writer::PassageDrain => {
            drain(fixture);
            let record = StoragePredicate::Eq(Column::new("corpus_passages", "content_id"), TypedValue::Text("writer-new".into()));
            assert!(fixture.storage.row_store().count("corpus_passages", Some(&record)).expect("passage rows") > 0,
                "this must take the passage branch, not the whole-content branch");
        }
        Writer::Backfill => {
            assert!(fixture.engine.backfill_provider_coverage(NOW, 500).expect("public coverage backfill") > 0);
            assert_eq!(fixture.engine.covered_count(MODEL).expect("backfilled coverage"), Some(2));
        }
        Writer::Reconcile => {
            fixture.engine.reconcile_configured_providers(NOW).expect("reconcile with missing provider coverage");
            assert!(fixture.engine.backfill_provider_coverage(NOW, 500).unwrap() > 0);
            assert_eq!(fixture.engine.covered_count(MODEL).expect("backfilled after reconcile"), Some(2));
        }
        Writer::Recompose => assert!(fixture.engine.recompose_dense_vector("seed-a").expect("recompose real record")),
    }
}

fn run(writer: Writer, released: bool) {
    let root = std::env::temp_dir().join(format!("corpus-writer-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir(&root).expect("create owned scratch directory");
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(EstateConfiguration::new(
            uuid::Uuid::new_v4(), BackendConfiguration::Sqlite {
                path: root.join("estate.sqlite").display().to_string(), busy_timeout_secs: 5.0,
            },
        )).expect("open disposable SQLite storage"));
        let fixture = make_fixture(Arc::clone(&storage), writer, released);
        let assertions = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            exercise(writer, &fixture);
            let claimed = VectorRepresentationClaims::new(Arc::clone(&storage)).claims(corpus_kit::CLAIMS_CONSUMER).expect("claims after writer");
            let floats = storage.row_store().count("vectors", Some(&float_rows())).expect("float rows after writer");
            if released {
                assert!(!claimed.contains(&lane_one()), "{writer:?}: the released claim stays released");
                assert_eq!(floats, 0, "{writer:?}: the released provider gets no float rows");
            } else {
                assert!(floats > 0, "{writer:?}: the new provider really writes float rows");
                // Recompose writes rows only, without registering even a new provider.
                assert_eq!(claimed.contains(&lane_one()), writer != Writer::Recompose);
            }
        }));
        fixture.engine.drop_ingest_queue();
        storage.close().expect("close SQLite fixture");
        if let Err(failure) = assertions { std::panic::resume_unwind(failure); }
    }));
    std::fs::remove_dir_all(&root).expect("remove owned SQLite fixture after success or assertion failure");
    if let Err(failure) = outcome { std::panic::resume_unwind(failure); }
}

macro_rules! writer_twins {
    ($released:ident, $new:ident, $writer:expr) => {
        #[test] fn $released() { run($writer, true); }
        #[test] fn $new() { run($writer, false); }
    };
}
writer_twins!(released_batch, new_provider_batch, Writer::Batch);
writer_twins!(released_whole_drain, new_provider_whole_drain, Writer::WholeDrain);
writer_twins!(released_direct, new_provider_direct, Writer::Direct);
writer_twins!(released_backfill, new_provider_backfill, Writer::Backfill);
writer_twins!(released_reconcile, new_provider_reconcile, Writer::Reconcile);
writer_twins!(released_recompose, new_provider_recompose, Writer::Recompose);
#[cfg(feature = "standalone-passages")]
writer_twins!(released_passage_drain, new_provider_passage_drain, Writer::PassageDrain);
