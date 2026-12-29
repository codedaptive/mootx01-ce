// codechi:test rit
// ─── Seeding tests ────────────────────────────────────────────────────────────

use std::sync::Arc;

use genius_locus_kit::EstateCoordinator;
use locus_kit::drawer_store::DrawerStore;

use super::support::{open_one_with_store, SpyResolver, NOW};

/// `activate_span_encoder` at open seeds the bundled encoder row before
/// reading the registry when no active row exists, so an estate provisioned with the
/// encoder key is encoder-active from its first open. The resolver spy
/// confirms the seeded MODEL_ID was read, not the floor model.
///
/// Twin of Swift `EncoderActivationTests.provisionSeedsTheActiveEncoderRowAndActivatesUnderIt`.
#[test]
fn encoder_activation_seeds_the_default_encoder_row() {
    use corpus_kit_providers::EncoderModelSeed;
    use locus_kit::encoder_model_store::EncoderModelStore;

    let spy_calls = std::sync::Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
    let (mut coord, handle, store) = open_one_with_store();
    coord.set_model_directory_resolver(Box::new(SpyResolver(std::sync::Arc::clone(&spy_calls))));
    coord
        .provision_embedding_provider(&handle, EstateCoordinator::ENCODER_PROVIDER_ID)
        .expect("provision");

    // Activation seeds first: after this call the active row must exist.
    coord.apply_provisioned_embedding_provider(&handle);

    let storage = store.storage().expect("InMemoryDrawerStore must expose its storage");
    let registry = EncoderModelStore::new(storage);
    let row = registry
        .active()
        .expect("active() must not fail")
        .expect("active row must exist after activation seeds it");
    assert_eq!(row.model_id, EncoderModelSeed::MODEL_ID);
    assert!(row.is_active());
    // The resolver saw MODEL_ID, proving activation read the seeded row and
    // not the floor model (minilm-l6-v2-w60).
    // The cross encoder activates right after the span encoder, so a build
    // that can load one asks for its model second.
    let seen = spy_calls.lock().unwrap();
    #[cfg(feature = "cross-encoder")]
    assert_eq!(
        seen.as_slice(),
        &[EncoderModelSeed::MODEL_ID, corpus_kit::encoder::CrossEncoderProfile::minilm_l6().model_id.as_str()]
    );
    #[cfg(not(feature = "cross-encoder"))]
    assert_eq!(seen.as_slice(), &[EncoderModelSeed::MODEL_ID]);
    drop(seen);
    // No model directory in tests: encoder and rerank stage are not registered.
    assert!(coord.registered_span_encoder(&handle).is_none());
    assert!(!coord.is_span_rerank_registered(&handle));
    // seed_default_encoder_model_if_absent is idempotent.
    let again = coord
        .seed_default_encoder_model_if_absent(&handle)
        .expect("seed must not fail");
    assert!(!again, "seed must be idempotent when a row already exists");
    assert_eq!(registry.all().expect("all() must not fail").len(), 1);
}

/// `wire_glk_substores` seeds the active encoder row through
/// `activate_span_encoder` (`seed_if_absent` true), so the serve-open path activates the encoder from
/// the first open of a provisioned estate.
///
/// Twin of Swift `EncoderActivationTests.serveOpenPathSeedsThroughWireGLKSubstores`.
#[test]
fn wire_glk_substores_seeds_through_the_open_path() {
    use corpus_kit_providers::{default_ensemble, EncoderModelSeed};
    use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
    use locus_kit::drawer_operational::CaptureChannel;
    use locus_kit::encoder_model_store::EncoderModelStore;
    use locus_kit::estate_types::LatticeAnchor;
    use locus_kit::frames::CaptureFrame;
    use persistence_kit::inmemory::InMemoryStorage;
    use uuid::Uuid;

    let (mut coord, handle, store) = open_one_with_store();
    coord.provision_default_encoder_if_absent(&handle).expect("provision encoder key");

    let storage = store.storage().expect("storage must be accessible");
    let registry = EncoderModelStore::new(Arc::clone(&storage));
    // Pre-wire: no active row; seeding happens inside activate_span_encoder.
    assert!(
        registry.active().expect("active() must not fail").is_none(),
        "no row before wire_glk_substores"
    );

    // A fresh InMemoryStorage stamped at the current estate format, mirroring
    // wire_inmemory_semantic_recall in AriaMcpKit/rust/src/estate_registry.rs.
    let backing: Arc<dyn persistence_kit::storage::Storage> =
        Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    EstateFormatStore::new(Arc::clone(&backing))
        .stamp(EstateFormatVersion::CURRENT, NOW)
        .expect("format stamp must succeed");

    coord
        .wire_glk_substores(&handle, backing, default_ensemble(), NOW)
        .expect("wire_glk_substores must succeed");

    // Post-wire: the active row must be seeded with MODEL_ID.
    let row = registry
        .active()
        .expect("active() must not fail")
        .expect("active row must be seeded by wire_glk_substores");
    assert_eq!(row.model_id, EncoderModelSeed::MODEL_ID);

    // Span rows are empty until the span-encode signal runs.
    let frame = CaptureFrame::new(
        "hello world",
        CaptureChannel::Typed,
        "inbox",
        LatticeAnchor::udc("0"),
        "test",
        EncoderModelSeed::MODEL_ID,
    );
    let drawer = coord.capture(&handle, frame, NOW).expect("capture must succeed");
    let span_rows = coord
        .vector_store_for(&handle)
        .expect("vector store must be registered after wire_glk_substores")
        .span_vectors(&[drawer.id.as_str()], EncoderModelSeed::MODEL_ID)
        .expect("span_vectors must not fail");
    assert!(span_rows.is_empty(), "span rows are empty until the signal drains them");
}

/// Activation on a handle whose storage is gone (the estate was closed): the
/// seed and the record read both fail, and no substitute model is requested
/// in their place. Twin of Swift
/// `EncoderLaneOffTests.storageGoneRegistersNothing`.
#[test]
fn activation_with_storage_gone_registers_nothing() {
    let spy_calls = std::sync::Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
    let (mut coord, handle, _store) = open_one_with_store();
    coord.set_model_directory_resolver(Box::new(SpyResolver(std::sync::Arc::clone(&spy_calls))));
    coord
        .provision_embedding_provider(&handle, EstateCoordinator::ENCODER_PROVIDER_ID)
        .expect("provision");
    coord.close(&handle).expect("close");
    let requested_before = spy_calls.lock().unwrap().len();

    coord.activate_span_encoder(&handle, true);
    let requested = spy_calls.lock().unwrap()[requested_before..].to_vec();
    assert!(
        requested.is_empty(),
        "no model is requested for a handle with no storage, got {requested:?}"
    );
    assert!(coord.registered_span_encoder(&handle).is_none());
}
