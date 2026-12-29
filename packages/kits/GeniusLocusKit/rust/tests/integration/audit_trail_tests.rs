use std::sync::Arc;

use genius_locus_kit::{EstateCoordinator, VerbDispatchError};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use persistence_kit::inmemory::InMemoryStorage;
use substrate_types::hlc::HLCGenerator;
use uuid::Uuid;

#[test]
fn audit_trail() {
    const NOW: i64 = 1_750_000_000_000;
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let store: Arc<dyn DrawerStore> = Arc::new(
        InMemoryDrawerStore::with_storage(storage, NOW, Some(HLCGenerator::new(73)))
            .expect("drawer store"),
    );
    let mut coordinator = EstateCoordinator::new();
    let handle = coordinator
        .open_with_federation(store, OwnerCredentials::new("audit-owner"), 0, 100, true)
        .expect("open estate");
    let frame = || CaptureFrame::new(
        "audit trail", CaptureChannel::Typed, "study", LatticeAnchor::udc("0"), "owner", "test-v1",
    );
    let drawer = coordinator.capture(&handle, frame(), NOW).expect("capture");
    coordinator.capture(&handle, frame(), NOW).expect("capture another drawer");
    coordinator.withdraw(&handle, &drawer.id, Some("obsolete"), NOW + 1).expect("withdraw");

    let before = coordinator.audit_trail(&handle, &drawer.id).expect("mounted trail");
    assert_eq!(before.iter().map(|event| event.verb.as_str()).collect::<Vec<_>>(), ["capture", "retract"]);
    assert!(before.windows(2).all(|pair| pair[0].hlc < pair[1].hlc), "trail must be strictly HLC-ascending");
    assert!(coordinator.audit_trail(&handle, &Uuid::new_v4().to_string()).expect("unknown row").is_empty());
    assert!(matches!(coordinator.audit_trail(&handle, "not-a-uuid"), Err(VerbDispatchError::Verb(_))));

    coordinator.quiesce(&handle).expect("quiesce");
    let after = coordinator.audit_trail(&handle, &drawer.id).expect("quiesced trail");
    assert_eq!(
        after.iter().map(|event| event.event_id).collect::<Vec<_>>(),
        before.iter().map(|event| event.event_id).collect::<Vec<_>>()
    );

    coordinator.close(&handle).expect("close");
    assert!(matches!(coordinator.audit_trail(&handle, &drawer.id), Err(VerbDispatchError::EstateNotOpen { .. })));
}
