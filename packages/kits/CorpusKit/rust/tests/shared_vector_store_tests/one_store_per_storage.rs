// codechi:test zit
// Past 150 lines: six cases of one rule, one vector store per storage instance, each opening corpora or engines over one storage, or two, a different way.
use super::*;

#[test]
fn corpus_and_engine_over_one_storage_hold_the_same_store() {
    let scratch = ScratchDir::new("corpus-and-engine");
    let storage = open_sqlite(&scratch.database(), Uuid::new_v4());

    let corpus = Corpus::open(Arc::clone(&storage), EmbeddingModelConfig::Deterministic)
        .expect("open corpus");
    let engine = CorpusContentEngine::standalone_on(Arc::clone(&storage), deterministic_models())
        .expect("open standalone engine");

    assert!(
        Arc::ptr_eq(&corpus.shared_vector_store(), &engine.shared_vector_store()),
        "a Corpus and an engine over one storage instance must hold one VectorStore"
    );
}

#[test]
fn two_engines_over_one_storage_hold_the_same_store() {
    let scratch = ScratchDir::new("two-engines");
    let storage = open_sqlite(&scratch.database(), Uuid::new_v4());

    let first = CorpusContentEngine::standalone_on(Arc::clone(&storage), deterministic_models())
        .expect("open first engine");
    let second = CorpusContentEngine::standalone_on(Arc::clone(&storage), deterministic_models())
        .expect("open second engine");

    assert!(
        Arc::ptr_eq(&first.shared_vector_store(), &second.shared_vector_store()),
        "two engines over one storage instance must hold one VectorStore"
    );
}

#[test]
fn engines_over_two_storage_instances_of_one_file_hold_different_stores() {
    let scratch = ScratchDir::new("two-storage-instances");
    let path = scratch.database();
    // The same estate id on both instances: they are two connections to one
    // estate, not two estates that happen to share a path.
    let estate = Uuid::new_v4();

    let first_storage = open_sqlite(&path, estate);
    let second_storage = open_sqlite(&path, estate);
    let first = CorpusContentEngine::standalone_on(first_storage, deterministic_models())
        .expect("open engine over first storage instance");
    let second = CorpusContentEngine::standalone_on(second_storage, deterministic_models())
        .expect("open engine over second storage instance");

    // The registry is keyed on the storage object's identity, not its path, so
    // two instances over one file get two stores, each bound to the storage
    // it was built over.
    assert!(
        !Arc::ptr_eq(&first.shared_vector_store(), &second.shared_vector_store()),
        "engines over distinct storage instances must hold distinct VectorStores"
    );
}

#[test]
fn corpus_and_engine_over_one_storage_each_recall_their_own_content() {
    let _guard = shared_lock();
    let scratch = ScratchDir::new("corpus-engine-recall");
    let storage = open_sqlite(&scratch.database(), Uuid::new_v4());

    let corpus = Corpus::open(Arc::clone(&storage), EmbeddingModelConfig::Deterministic)
        .expect("open corpus");
    let engine = CorpusContentEngine::standalone_on(Arc::clone(&storage), deterministic_models())
        .expect("open standalone engine");

    // Distinct vocabularies, so each query has one clear owner. Both ingests
    // run before either recall, so each recall reads a store that holds rows
    // written through both openers.
    corpus
        .ingest(
            "The lighthouse keeper keeps a logbook of every tide.",
            "corpus-doc",
            NOW,
        )
        .expect("corpus ingest");
    engine
        .ingest(
            "Glacier surveyors record the depth of every crevasse.",
            "engine-doc",
            NOW,
        )
        .expect("engine ingest");

    let corpus_hits = corpus
        .recall("lighthouse keeper logbook", 10, NOW)
        .expect("corpus recall");
    assert_eq!(
        corpus_hits.first().map(|hit| hit.chunk.source_id.as_str()),
        Some("corpus-doc"),
        "the corpus must recall its own content first"
    );

    let engine_hits = engine
        .recall("glacier crevasse depth", 10)
        .expect("engine recall");
    assert_eq!(
        engine_hits.first().map(|hit| hit.id.as_str()),
        Some("engine-doc"),
        "the engine must recall its own content first"
    );
}

#[test]
fn open_and_open_readonly_over_one_storage_hold_the_same_store() {
    let scratch = ScratchDir::new("open-readonly");
    let storage = open_sqlite(&scratch.database(), Uuid::new_v4());

    // The writable open migrates the schema. The read-only open below checks
    // the same declarations, finds them compatible, and must resolve the store
    // the writable engine already holds.
    let writable = CorpusContentEngine::standalone_on(Arc::clone(&storage), deterministic_models())
        .expect("open writable engine");

    let configuration = CorpusContentConfiguration::new(
        CorpusOperatingMode::Standalone,
        CorpusIndexUnitPolicy::WholeContent,
    )
    .expect("standalone whole-content configuration");
    let source: Arc<dyn CorpusContentSource> =
        Arc::new(CorpusDocumentStore::new(Arc::clone(&storage)));
    // Held in a named local so the registry's weak handle stays live.
    let readonly = CorpusContentEngine::open_readonly(
        Arc::clone(&storage),
        configuration,
        source,
        deterministic_models(),
    )
    .expect("open read-only engine");

    assert!(
        Arc::ptr_eq(&writable.shared_vector_store(), &readonly.shared_vector_store()),
        "an open and an open_readonly over one storage instance must hold one VectorStore"
    );
}

/// `open_with_provider` over one storage must hold the engine's store. Fails if
/// that seam builds its own store instead of calling `shared_for`.
#[cfg(feature = "test-seams")]
#[test]
fn provider_corpus_and_engine_over_one_storage_hold_the_same_store() {
    let scratch = ScratchDir::new("provider-corpus-and-engine");
    let storage = open_sqlite(&scratch.database(), Uuid::new_v4());

    let engine = CorpusContentEngine::standalone_on(Arc::clone(&storage), deterministic_models())
        .expect("open standalone engine");
    let corpus = Corpus::open_with_provider(Arc::clone(&storage), Box::new(ZeroProvider))
        .expect("open corpus with provider");

    assert!(
        Arc::ptr_eq(&corpus.shared_vector_store(), &engine.shared_vector_store()),
        "a provider-injected Corpus and an engine over one storage instance must hold one VectorStore"
    );
}
