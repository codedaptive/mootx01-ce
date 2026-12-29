// codechi:test rit
use super::*;

#[test]
fn corpus_open_refuses_a_storage_whose_store_has_another_sidecar() {
    let scratch = ScratchDir::new("sidecar-corpus");
    let storage = open_sqlite(&scratch.database(), Uuid::new_v4());

    // A live store for this storage, opened with a sidecar that is not the
    // default one (the default is `estate.vectors.vec` beside the database).
    // Held in a named local so the registry's weak handle stays live.
    let _squatter = VectorStore::shared_for(
        Arc::clone(&storage),
        Some(scratch.file("elsewhere.vec")),
    )
    .expect("squatter store");

    match Corpus::open(Arc::clone(&storage), EmbeddingModelConfig::Deterministic) {
        Err(CorpusKitError::InvalidConfiguration(_)) => {}
        Err(other) => panic!(
            "Corpus::open must refuse a sidecar mismatch with InvalidConfiguration, got {other:?}"
        ),
        Ok(_) => panic!(
            "Corpus::open must refuse a storage whose live store was opened with another sidecar"
        ),
    }
}

#[test]
fn engine_open_refuses_a_storage_whose_store_has_another_sidecar() {
    let scratch = ScratchDir::new("sidecar-engine");
    let storage = open_sqlite(&scratch.database(), Uuid::new_v4());

    // Same setup as the Corpus case: a live store with a non-default sidecar.
    let _squatter = VectorStore::shared_for(
        Arc::clone(&storage),
        Some(scratch.file("elsewhere.vec")),
    )
    .expect("squatter store");

    match CorpusContentEngine::standalone_on(Arc::clone(&storage), deterministic_models()) {
        Err(CorpusKitError::InvalidConfiguration(_)) => {}
        Err(other) => panic!(
            "standalone_on must refuse a sidecar mismatch with InvalidConfiguration, got {other:?}"
        ),
        Ok(_) => panic!(
            "standalone_on must refuse a storage whose live store was opened with another sidecar"
        ),
    }
}

/// `open_with_provider` must refuse a storage whose live store was opened with
/// another sidecar, with `InvalidConfiguration`. Fails if that seam builds its
/// own store: nothing consults the registry, so the open succeeds.
#[cfg(feature = "test-seams")]
#[test]
fn provider_corpus_open_refuses_a_storage_whose_store_has_another_sidecar() {
    let scratch = ScratchDir::new("sidecar-provider-corpus");
    let storage = open_sqlite(&scratch.database(), Uuid::new_v4());

    // Same setup as the Corpus::open case: a live store with a non-default sidecar.
    let _squatter = VectorStore::shared_for(
        Arc::clone(&storage),
        Some(scratch.file("elsewhere.vec")),
    )
    .expect("squatter store");

    match Corpus::open_with_provider(Arc::clone(&storage), Box::new(ZeroProvider)) {
        Err(CorpusKitError::InvalidConfiguration(_)) => {}
        Err(other) => panic!(
            "open_with_provider must refuse a sidecar mismatch with InvalidConfiguration, got {other:?}"
        ),
        Ok(_) => panic!(
            "open_with_provider must refuse a storage whose live store was opened with another sidecar"
        ),
    }
}
