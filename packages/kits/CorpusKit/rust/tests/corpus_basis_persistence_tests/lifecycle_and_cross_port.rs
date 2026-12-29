// codechi:test zit
use super::*;

// ── §5 lifecycle ──

#[test]
fn destroy_recall_index_wipes_basis() {
    let _g = shared_lock();
    let (path, _scratch) = scratch_path();
    let corpus = fresh_ri_corpus(storage_at(&path));
    for (i, doc) in RI_DOCS.iter().enumerate() {
        corpus
            .ingest(doc, &format!("doc-{i}"), NOW_MILLIS)
            .expect("ingest");
    }
    corpus.reindex(NOW_MILLIS).expect("reindex");

    let store = BasisStore::new(basis_storage_at(&path));
    assert!(store
        .load("random-indexing-v1", "1.1.0")
        .expect("load")
        .is_some());

    corpus.destroy_recall_index().expect("destroy");
    assert!(
        store
            .load("random-indexing-v1", "1.1.0")
            .expect("load")
            .is_none(),
        "destroy must wipe the basis row (no orphans)"
    );
}

#[test]
fn non_trainable_persists_no_basis() {
    let _g = shared_lock();
    let (path, _scratch) = scratch_path();
    let corpus =
        Corpus::open(storage_at(&path), EmbeddingModelConfig::Deterministic).expect("Corpus::open");
    corpus
        .ingest("car engine drive", "doc-0", NOW_MILLIS)
        .expect("ingest");
    corpus.reindex(NOW_MILLIS).expect("reindex");

    let store = BasisStore::new(basis_storage_at(&path));
    assert!(
        store
            .load("corpus-deterministic-v1", "1.0.0")
            .expect("load")
            .is_none(),
        "non-trainable provider persists no basis"
    );
}

// ── §6 cross-port conformance: persist → reopen → embed ──

#[test]
fn cross_port_persist_reopen_embed() {
    let _g = shared_lock();
    let fixture: RiBasisFixture =
        serde_json::from_slice(RI_FIXTURE).expect("ri_basis_blob.json valid");
    let expected_blob = decode_base64(&fixture.blob_base64);
    let probe = "car engine";
    let expected_bits = &fixture
        .embeddings
        .iter()
        .find(|e| e.text == probe)
        .expect("fixture must contain 'car engine' embedding")
        .float_bits;

    let (path, _scratch) = scratch_path();

    // Ingest the FIXED α corpus, reindex to train+persist a fresh basis on the
    // chunk texts, then assert the persisted blob is the α canonical blob
    // byte-for-byte. Training fresh (reconstruct from the empty blob) makes the
    // basis the canonical from-scratch one.
    {
        let corpus = legacy_ri_corpus(storage_at(&path));
        for (i, doc) in RI_DOCS.iter().enumerate() {
            corpus
                .ingest(doc, &format!("doc-{i}"), NOW_MILLIS)
                .expect("ingest");
        }
        corpus.reindex(NOW_MILLIS).expect("reindex");

        let store = BasisStore::new(basis_storage_at(&path));
        let persisted: PersistedBasis = store
            .load("random-indexing-v1", "1.0.0")
            .expect("load")
            .expect("basis row");
        assert_eq!(
            persisted.basis, expected_blob,
            "persisted basis blob must equal the α canonical blob byte-for-byte"
        );
    }

    // Reopen over the SAME on-disk file — load-on-open reconstructs the trained
    // provider from the persisted basis. The reopened corpus's embedding of the
    // fixed probe must equal the α canonical bit patterns. This proves
    // persist → reopen → embed is cross-port deterministic.
    let reopened = legacy_ri_corpus(storage_at(&path));
    let after = reopened.embed_float(probe).expect("embed_float");
    let after_bits: Vec<u32> = after.iter().map(|f| f.to_bits()).collect();
    assert_eq!(
        &after_bits, expected_bits,
        "reopened embedding must equal the α canonical 'car engine' bit patterns"
    );
}
