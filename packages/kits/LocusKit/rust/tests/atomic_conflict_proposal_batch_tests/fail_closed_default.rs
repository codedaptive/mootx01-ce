// codechi:test zit
//! g10: a store that implements neither filing path refuses by default.

use locus_kit::container_fingerprint_store::RoomLevelEntry;
use locus_kit::drawer::Drawer;
use locus_kit::drawer_store::{AtomicConflictProposalRequest, DrawerStore};
use locus_kit::error::LocusKitError;
use locus_kit::manifest::ManifestValues;

use super::support::{NOW, never_suppress};

/// A store that implements neither filing method. It supplies only the four methods
/// the trait requires, so both filing entries reach the trait defaults.
struct NeitherBatchStore;

fn unavailable() -> LocusKitError {
    LocusKitError::DatabaseUnavailable("test store has no storage".to_owned())
}

impl DrawerStore for NeitherBatchStore {
    fn read_manifest(&self) -> Result<ManifestValues, LocusKitError> {
        Err(unavailable())
    }

    fn set_meta(&self, _key: &str, _value: &str) -> Result<(), LocusKitError> {
        Err(unavailable())
    }

    fn all_drawers(&self) -> Result<Vec<Drawer>, LocusKitError> {
        Err(unavailable())
    }

    fn room_level_fingerprints(&self) -> Result<Vec<RoomLevelEntry>, LocusKitError> {
        Err(unavailable())
    }
}

/// G10: a store without the transaction seam refuses both entries. It does not
/// answer `Stale` or an empty batch.
#[test]
fn g10_fail_closed_default() {
    let store = NeitherBatchStore;
    let candidate = AtomicConflictProposalRequest {
        source_drawer_id: String::new(),
        target_drawer_id: String::new(),
        pair_key: String::new(),
        tier: 1,
        renewal_identity: String::new(),
        label: String::new(),
        replay_identity: String::new(),
        source_digest: String::new(),
        evidence_digest: String::new(),
        decline_suppresses: never_suppress,
    };
    assert!(matches!(
        store.atomic_file_conflict_proposal(&candidate, NOW),
        Err(LocusKitError::DatabaseUnavailable(_))
    ));
    assert!(matches!(
        store.atomic_file_conflict_proposals(&[candidate], NOW),
        Err(LocusKitError::DatabaseUnavailable(_))
    ));
    assert!(matches!(store.atomic_file_conflict_proposals(&[], NOW), Err(LocusKitError::DatabaseUnavailable(_))));
}
