// codechi:test rit
use std::sync::Arc;
use corpus_kit::corpus::EmbeddingModelConfig;
use genius_locus_kit::coordinator::EstateCoordinator;
use locus_kit::estate_types::OwnerCredentials;

use super::support::{NOW, make_stores, glk_params};

// MARK: - R-217: destroy keeps canonical content and the identity key
//
// Contract db-create-cleanup-parity-2 (GLK part), vectors T1 and T2. destroy
// runs the corpus recall-index teardown, the vector-store teardown, then close.
// It disposes of no key and rewrites no canonical row (R-217). T1 fails if
// destroy blanks drawer content. T2 guards the manifest public key, the only
// identity key material Rust keeps.

/// Canonical drawer content the R-217 destroy vector stores and reads back.
const R217_CANONICAL_CONTENT: &str = "R-217 canonical content survives destroy";

/// T1: destroy leaves a stored drawer's canonical content exactly as stored,
/// and the drawer count unchanged. The drawer is read back through the same
/// DrawerStore handle the estate was provisioned on.
#[test]
// slow: provision seeds hint drawers whose SSC-facts enrichment calls eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn destroy_leaves_canonical_drawer_content_intact() {
    use locus_kit::drawer_operational::CaptureChannel;
    use locus_kit::estate_types::LatticeAnchor;
    use locus_kit::frames::CaptureFrame;

    let (new_database, store, storage) = make_stores();
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .provision(
            new_database,
            Arc::clone(&store),
            storage,
            None,
            OwnerCredentials::new("r217-destroy-content"),
            glk_params("R217DestroyContent"),
            vec![EmbeddingModelConfig::Deterministic],
        )
        .expect("provision must succeed");

    let frame = CaptureFrame::new(
        R217_CANONICAL_CONTENT,
        CaptureChannel::Typed,
        "inbox",
        LatticeAnchor::udc("001"),
        "r217",
        "test-v1",
    );
    let stored = coord
        .estate_for(&handle)
        .expect("estate must be open")
        .capture(frame, NOW)
        .expect("capture must succeed");
    let count_before = store.all_drawers().expect("all_drawers must succeed").len();

    coord.destroy(&handle).expect("destroy must succeed");

    let after = store
        .get_drawer(&stored.id)
        .expect("get_drawer must succeed after destroy")
        .expect("the stored drawer must still exist after destroy");
    assert_eq!(
        after.content, R217_CANONICAL_CONTENT,
        "destroy must leave the canonical drawer content exactly as stored"
    );
    let count_after = store.all_drawers().expect("all_drawers must succeed").len();
    assert_eq!(
        count_after, count_before,
        "destroy must leave the drawer count unchanged; before={}, after={}",
        count_before, count_after
    );
}

/// T2: destroy leaves the estate's identity key intact. The Rust port holds no
/// private key (the manifest keeps only the Ed25519 public half), so the key
/// this test reads is the manifest's `ed25519_public_key`, minted by the
/// federating provision. It must read back identical after destroy.
#[test]
// slow: provision seeds hint drawers whose SSC-facts enrichment calls eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn destroy_leaves_identity_key_intact() {
    let (new_database, store, storage) = make_stores();
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .provision(
            new_database,
            Arc::clone(&store),
            storage,
            None,
            OwnerCredentials::new("r217-destroy-identity"),
            glk_params("R217DestroyIdentity"),
            vec![EmbeddingModelConfig::Deterministic],
        )
        .expect("provision must succeed");

    let key_before = store
        .read_manifest()
        .expect("read_manifest must succeed before destroy")
        .ed25519_public_key
        .expect("a federating provision must mint the manifest Ed25519 public key");

    coord.destroy(&handle).expect("destroy must succeed");

    let key_after = store
        .read_manifest()
        .expect("read_manifest must succeed after destroy")
        .ed25519_public_key;
    assert_eq!(
        key_after,
        Some(key_before),
        "destroy must leave the estate's identity key intact"
    );
}
