// codechi:test rit
// hybrid_recall_preference_read.rs
//
// S-197 declared read: `hybrid_recall` reads the estate preference
// `chest_recall_diversity` when the caller's tuning leaves `chest_diversity`
// off. An error from that read must surface to the caller, not read as "off".
// When the caller sets `chest_diversity`, the flag decides and the preference
// is not read at all.
//
// The refusal comes from an estate whose store keeps the trait default
// `storage() -> None`: the coordinator records no storage for the handle, so
// the preference table read fails with `UnderlyingEstateFailure` under the verb
// "preferenceTable", while the recall verb itself still succeeds.

use crate::serial;

use std::sync::Arc;

use genius_locus_kit::{EstateCoordinator, EstateHandle, VerbDispatchError, VerbError};
use locus_kit::drawer::Drawer;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::error::LocusKitError;
use locus_kit::estate_types::OwnerCredentials;
use locus_kit::filter::{Filter, RecallFrame};
use neuron_kit::hybrid_recall::{hybrid_recall, RecallFrameTuning};
use uuid::Uuid;

/// Epoch milliseconds for every store, filing and recall in this file.
const NOW_MS: i64 = 1_750_000_000_000;
/// Parent node of the filed drawer; any fixed UUID serves.
const PARENT: &str = "00000000-0000-4000-8000-000000000001";

// A store that keeps the trait default `storage() -> None`. It forwards only the
// required trait methods to the inner store; its write methods keep the trait
// defaults, which fail loudly, so the drawer is filed on the inner store before
// it is wrapped. `audit_events_for_row` keeps its default: no test here reads
// the audit trail.
struct StorageLessDrawerStore(InMemoryDrawerStore);

impl DrawerStore for StorageLessDrawerStore {
    fn read_manifest(&self) -> Result<locus_kit::manifest::ManifestValues, LocusKitError> {
        self.0.read_manifest()
    }

    fn set_meta(&self, key: &str, value: &str) -> Result<(), LocusKitError> {
        self.0.set_meta(key, value)
    }

    fn all_drawers(&self) -> Result<Vec<Drawer>, LocusKitError> {
        self.0.all_drawers()
    }

    fn room_level_fingerprints(
        &self,
    ) -> Result<Vec<locus_kit::container_fingerprint_store::RoomLevelEntry>, LocusKitError> {
        self.0.room_level_fingerprints()
    }
}

// An estate with no storage, holding one drawer filed on the inner store.
fn open_storage_less() -> (EstateCoordinator, EstateHandle) {
    let inner = InMemoryDrawerStore::new(NOW_MS, None).expect("inner store");
    let mut drawer = Drawer::new(
        Uuid::new_v4().to_string(),
        "storage-less drawer body",
        PARENT,
        "bilby",
        NOW_MS,
        "test-v1",
    );
    drawer.udc_code = "001".to_string();
    inner.add_drawer(&drawer, NOW_MS).expect("file drawer on inner store");
    let store: Arc<dyn DrawerStore> = Arc::new(StorageLessDrawerStore(inner));
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .open(store, OwnerCredentials::new("storage-less-owner"), 0, 100)
        .expect("open storage-less estate");
    (coord, handle)
}

fn frame() -> RecallFrame {
    RecallFrame::new(vec![Filter::Unconfirmed])
}

/// With the default tuning (`chest_diversity` off), `hybrid_recall` reads the
/// `chest_recall_diversity` preference; on a storage-less estate that read
/// fails, and the error must reach the caller as
/// `UnderlyingEstateFailure { verb: "preferenceTable" }` instead of reading as
/// "off". The direct `coord.recall` assertion proves the recall verb succeeds
/// over the same estate, so the error can only come from the preference read.
#[test]
fn hybrid_recall_surfaces_preference_read_refusal() {
    // hybrid_recall emits recall telemetry; keep it out of other files' captures.
    let _guard = serial::shared();
    let (coord, handle) = open_storage_less();

    coord
        .recall(&handle, frame(), NOW_MS)
        .expect("the recall verb succeeds over a storage-less estate");

    let tuning = RecallFrameTuning::default();
    assert!(!tuning.chest_diversity, "the default tuning leaves chest diversity to the estate preference");
    let result = hybrid_recall(&coord, &handle, frame(), &tuning, NOW_MS, &[]);
    match result {
        Err(VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure { verb, .. })) => {
            assert_eq!(verb, "preferenceTable", "the preference read error must surface under its own verb");
        }
        other => panic!(
            "expected Err(UnderlyingEstateFailure {{ verb: \"preferenceTable\" }}) from the preference read; got {other:?}"
        ),
    }
}

/// With `chest_diversity` set by the caller, `hybrid_recall` takes the caller's
/// flag and never reads the estate preference, so recall over the same
/// storage-less estate returns Ok.
#[test]
fn hybrid_recall_skips_preference_read_when_caller_sets_chest_diversity() {
    // hybrid_recall emits recall telemetry; keep it out of other files' captures.
    let _guard = serial::shared();
    let (coord, handle) = open_storage_less();

    let tuning = RecallFrameTuning { chest_diversity: true, ..RecallFrameTuning::default() };
    let result = hybrid_recall(&coord, &handle, frame(), &tuning, NOW_MS, &[]);
    assert!(
        result.is_ok(),
        "the caller's chest_diversity flag short-circuits the preference read; got {result:?}"
    );
}
