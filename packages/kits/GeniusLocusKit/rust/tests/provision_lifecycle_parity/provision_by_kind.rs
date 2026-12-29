// codechi:test rit
// Past 150 lines: its eight T1-T3 tests are the provision cases of the three estate kinds, kept
// together.

use corpus_kit::corpus::EmbeddingModelConfig;
use genius_locus_kit::coordinator::{EstateCoordinator, EstateKind, EstateLifetime, EstateProvisionParams, SyncMode};
use locus_kit::estate_types::OwnerCredentials;

use super::support::{make_stores, glk_params, corpus_only_params, locus_only_params};

// MARK: - T1: provision(Glk) — kind-prefixed profile + VectorStore + Corpus wired

/// provision(Glk) stores the kind-prefixed framework profile ("GLK:KnowledgeWork").
#[test]
// slow: provision seeds hint drawers whose SSC-facts enrichment calls eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn t1a_provision_glk_stores_kind_prefixed_profile() {
    let mut coord = EstateCoordinator::new();
    let (new_database, store, storage) = make_stores();

    let handle = coord
        .provision(new_database, store, storage, None, OwnerCredentials::new("owner"), glk_params("TestGLK"), vec![EmbeddingModelConfig::Deterministic])
        .expect("provision(Glk) should succeed");

    let estate = coord.estate_for(&handle).expect("estate must be open");
    let manifest = estate.manifest().expect("manifest must be readable");
    assert_eq!(
        manifest.framework_profile, "GLK:KnowledgeWork",
        "provision(Glk) must store kind-prefixed profile in the manifest"
    );
    assert_eq!(manifest.estate_name, "TestGLK", "estate name must round-trip");
}

/// provision(Glk) wires a VectorStore into the scored-recall registry.
/// The vector store is accessible via the coordinator's internal registry
/// (corpus_kits/vector_stores) for the issued handle.
#[test]
// slow: provision seeds hint drawers whose SSC-facts enrichment calls eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn t1b_provision_glk_wires_vector_store() {
    let mut coord = EstateCoordinator::new();
    let (new_database, store, storage) = make_stores();

    let handle = coord
        .provision(new_database, store, storage, None, OwnerCredentials::new("owner"), glk_params("TestGLK"), vec![EmbeddingModelConfig::Deterministic])
        .expect("provision(Glk) should succeed");

    // A VectorStore must be wired — its presence activates the vector lane in recall_scored.
    let vs_present = coord.has_vector_store(&handle);
    assert!(vs_present, "provision(Glk) must wire a VectorStore into the registry");
}

/// provision(Glk) wires a Corpus into the BM25 recall registry.
#[test]
// slow: provision seeds hint drawers whose SSC-facts enrichment calls eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn t1c_provision_glk_wires_corpus() {
    let mut coord = EstateCoordinator::new();
    let (new_database, store, storage) = make_stores();

    let handle = coord
        .provision(new_database, store, storage, None, OwnerCredentials::new("owner"), glk_params("TestGLK"), vec![EmbeddingModelConfig::Deterministic])
        .expect("provision(Glk) should succeed");

    let corpus_present = coord.has_corpus(&handle);
    assert!(corpus_present, "provision(Glk) must wire a Corpus into the registry");
}

/// provision(Glk) stores zoomWindowLow and zoomWindowHigh in the manifest.
#[test]
// slow: provision seeds hint drawers whose SSC-facts enrichment calls eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn t1d_provision_glk_stores_zoom_window() {
    let mut coord = EstateCoordinator::new();
    let (new_database, store, storage) = make_stores();
    let params = EstateProvisionParams {
        estate_name: "ZoomTest".to_string(),
        kind: EstateKind::Glk,
        zoom_window_low: 3,
        zoom_window_high: 12,
        framework_profile: "ZoomProfile".to_string(),
        sync_mode: SyncMode::None,
        lifetime: EstateLifetime::Durable,
    };

    let handle = coord
        .provision(new_database, store, storage, None, OwnerCredentials::new("owner"), params, vec![EmbeddingModelConfig::Deterministic])
        .expect("provision should succeed");

    assert_eq!(handle.zoom_window_low, 3, "zoom_window_low must round-trip through the handle");
    assert_eq!(handle.zoom_window_high, 12, "zoom_window_high must round-trip through the handle");
}

// MARK: - T2: provision(CorpusOnly) — Corpus wired, VectorStore absent

/// provision(CorpusOnly) stores the CorpusOnly-prefixed framework profile.
#[test]
// slow: provision seeds hint drawers whose SSC-facts enrichment calls eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn t2a_provision_corpus_only_stores_kind_prefixed_profile() {
    let mut coord = EstateCoordinator::new();
    let (new_database, store, storage) = make_stores();

    let handle = coord
        .provision(new_database, store, storage, None, OwnerCredentials::new("owner"), corpus_only_params("TestCorpusOnly"), vec![EmbeddingModelConfig::Deterministic])
        .expect("provision(CorpusOnly) should succeed");

    let estate = coord.estate_for(&handle).expect("estate");
    let manifest = estate.manifest().expect("manifest");
    assert_eq!(
        manifest.framework_profile, "CorpusOnly:CorpusTest",
        "provision(CorpusOnly) must store CorpusOnly-prefixed profile"
    );
}

/// provision(CorpusOnly) wires a Corpus but does NOT register a standalone VectorStore.
///
/// Per GENIUSLOCUSKIT_SPEC § PROVISION, EstateKind: CorpusOnly estates have
/// Corpus (BM25 + internal vectors) but no separately-registered VectorStore
/// for the standalone vector lane.
#[test]
// slow: provision seeds hint drawers whose SSC-facts enrichment calls eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn t2b_provision_corpus_only_wires_corpus_not_vector_store() {
    let mut coord = EstateCoordinator::new();
    let (new_database, store, storage) = make_stores();

    let handle = coord
        .provision(new_database, store, storage, None, OwnerCredentials::new("owner"), corpus_only_params("TestCorpusOnly"), vec![EmbeddingModelConfig::Deterministic])
        .expect("provision(CorpusOnly) should succeed");

    let corpus_present = coord.has_corpus(&handle);
    let vs_present = coord.has_vector_store(&handle);
    assert!(corpus_present, "provision(CorpusOnly) must wire a Corpus");
    assert!(!vs_present, "provision(CorpusOnly) must NOT wire a standalone VectorStore");
}

// MARK: - T3: provision(LocusOnly) — no sub-stores wired

/// provision(LocusOnly) stores the LocusOnly-prefixed profile.
#[test]
fn t3a_provision_locus_only_stores_kind_prefixed_profile() {
    let mut coord = EstateCoordinator::new();
    let (new_database, store, storage) = make_stores();

    let handle = coord
        .provision(new_database, store, storage, None, OwnerCredentials::new("owner"), locus_only_params("TestLocusOnly"), vec![EmbeddingModelConfig::Deterministic])
        .expect("provision(LocusOnly) should succeed");

    let estate = coord.estate_for(&handle).expect("estate");
    let manifest = estate.manifest().expect("manifest");
    assert_eq!(
        manifest.framework_profile, "LocusOnly:MinimalProfile",
        "provision(LocusOnly) must store LocusOnly-prefixed profile"
    );
}

/// provision(LocusOnly) wires no sub-stores — neither Corpus nor VectorStore.
#[test]
fn t3b_provision_locus_only_wires_no_sub_stores() {
    let mut coord = EstateCoordinator::new();
    let (new_database, store, storage) = make_stores();

    let handle = coord
        .provision(new_database, store, storage, None, OwnerCredentials::new("owner"), locus_only_params("TestLocusOnly"), vec![EmbeddingModelConfig::Deterministic])
        .expect("provision(LocusOnly) should succeed");

    let corpus_present = coord.has_corpus(&handle);
    let vs_present = coord.has_vector_store(&handle);
    assert!(!corpus_present, "provision(LocusOnly) must NOT wire a Corpus");
    assert!(!vs_present, "provision(LocusOnly) must NOT wire a VectorStore");
}
