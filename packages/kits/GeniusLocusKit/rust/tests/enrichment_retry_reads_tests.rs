// codechi:test rit
use std::sync::Arc;

use genius_locus_kit::{EstateCoordinator, VerbDispatchError, VerbError};
use locus_kit::{drawer_operational::CaptureChannel, drawer_store::DrawerStore, drawer_store_inmemory::InMemoryDrawerStore, estate_types::{LatticeAnchor, OwnerCredentials}, frames::CaptureFrame};

#[test]
fn update_enrichment_status_writes_audited_retry() {
    for quiesced in [false, true] {
        let store = Arc::new(InMemoryDrawerStore::new(1_800_000_000_000, None).unwrap());
        let mut kit = EstateCoordinator::new();
        let handle = kit.open(store.clone() as Arc<dyn DrawerStore>, OwnerCredentials::new("retry"), 0, 100).unwrap();
        genius_locus_kit::hydration::open_estate_layout(store.storage().unwrap().as_ref()).unwrap();
        let frame = CaptureFrame::new("retry drawer", CaptureChannel::Typed, "retry", LatticeAnchor::udc("510.000"), "retry", "model");
        let drawer = kit.capture(&handle, frame, 1_800_000_000_000).unwrap();
        if quiesced { kit.quiesce(&handle).unwrap(); }
        kit.update_enrichment_status(&handle, &drawer.id, 137_438_953_474, "maintenance-daemon", 1_800_000_060_000).unwrap();
        let estate = kit.estate_for(&handle).unwrap();
        assert_eq!(estate.get_drawer(&drawer.id).unwrap().unwrap().provenance, 137_438_953_474);
        let trail = estate.audit_trail(&drawer.id).unwrap();
        assert!(trail.iter().any(|event| event.actor == "maintenance-daemon" && event.reason.as_deref() == Some("maintenance: enrichment-status retry")));
        assert!(matches!(kit.update_enrichment_status(&handle, "absent", 2, "maintenance-daemon", 1_800_000_060_000), Err(VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure { .. }))));
        kit.close(&handle).unwrap();
        assert!(matches!(kit.update_enrichment_status(&handle, &drawer.id, 2, "maintenance-daemon", 1_800_000_060_000), Err(VerbDispatchError::EstateNotOpen { .. })));
    }
}
