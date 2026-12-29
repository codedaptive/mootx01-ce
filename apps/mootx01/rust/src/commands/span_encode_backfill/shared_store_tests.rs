// codechi:test rit
//! commands/span_encode_backfill/shared_store_tests.rs — the backfill resolves its vector store through
//! the one-store registry.

use super::run;
use corpus_kit::encoder::PlacementUnit;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::encoder_model_store::EncoderModelStore;
use std::sync::Arc;
use support::NOW_MILLIS;
use synapsekit::VectorStore;

mod support;

/// T1: the span-encode backfill resolves its vector store through the
/// one-store registry (`VectorStore::shared_for`), with no sidecar, as its
/// first action.
///
/// Setup: the storage of a drawer store has the vector schema open, and the
/// one live store for it is held with a sidecar at `<tmpdir>/other.vec`. The
/// backfill then runs over that same storage with an empty data directory,
/// so no model is on disk.
///
/// Proves: the backfill's lookup is refused with the registry's
/// `StoreConfigurationMismatch` (the error text carries that variant name),
/// and the refusal comes before the encoder registry is seeded, so no active
/// encoder row is written.
///
/// What it guards: a backfill that built its own store would not see the
/// held store's sidecar, would seed the registry, find no model directory and
/// return `Ok(ModelUnavailable(..))`. The `Err` and the empty registry rule
/// that out.
#[test]
fn backfill_refuses_a_storage_whose_live_store_has_another_sidecar() {
    let drawers = InMemoryDrawerStore::new(NOW_MILLIS, None).expect("drawer store");
    let storage = drawers.storage().expect("drawer store exposes its storage");
    storage
        .open(&VectorStore::schema_declaration())
        .expect("open vector schema");
    let sidecar_dir = tempfile::tempdir().expect("sidecar tempdir");
    // Bound for the whole test: the registry holds only a weak handle, so the
    // live store must outlive the backfill call for the lookup to see it.
    let _held = VectorStore::shared_for(
        Arc::clone(&storage),
        Some(sidecar_dir.path().join("other.vec")),
    )
    .expect("hold the store opened with a sidecar");
    let data_dir = tempfile::tempdir().expect("empty data directory");

    let result = run(
        Arc::clone(&storage),
        &drawers,
        data_dir.path(),
        NOW_MILLIS,
        PlacementUnit::Cpu,
    );

    match result {
        Err(message) => {
            assert!(message.to_string().contains("StoreConfigurationMismatch"),
                "the backfill must refuse with the registry mismatch; got: {message}");
            let super::super::upgrade::StepCause::Owner { cause, .. } = message
                else { panic!("registry cause erased") };
            assert!(matches!(cause.as_ref().as_any().downcast_ref::<synapsekit::SynapseKitError>(),
                Some(synapsekit::SynapseKitError::StoreConfigurationMismatch(_))));
        },
        Ok(report) => panic!(
            "the backfill must refuse a storage whose live store has another sidecar, \
             but it returned Ok({report:?}): it built its own store instead of using the registry"
        ),
    }
    let active = EncoderModelStore::new(Arc::clone(&storage))
        .active()
        .expect("read the encoder registry");
    assert!(
        active.is_none(),
        "the refused lookup must fail before the encoder registry is seeded"
    );
}
