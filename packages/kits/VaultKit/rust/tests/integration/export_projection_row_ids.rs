use std::{collections::HashMap, sync::Arc};

use genius_locus_kit::{coordinator::EstateCoordinator, handle::EstateHandle};
use locus_kit::{
    adjectives::{AdjectiveExportability, AdjectiveSensitivity},
    drawer::Drawer,
    drawer_operational::CaptureChannel,
    drawer_store::DrawerStore,
    drawer_store_inmemory::InMemoryDrawerStore,
    estate_types::{LatticeAnchor, OwnerCredentials},
    frames::CaptureFrame,
};
use vault_kit::{DrawerMapping, VaultExportScope};

const NOW: i64 = 1_765_000_000_000;

fn estate_with_tiers() -> (EstateCoordinator, EstateHandle, Drawer, Drawer) {
    let mut coordinator = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coordinator
        .open(store, OwnerCredentials::new("projection-row-ids"), 0, 100)
        .unwrap();
    let [normal, _secret, private] = [
        ("normal note", AdjectiveSensitivity::Normal),
        ("secret note", AdjectiveSensitivity::Secret),
        ("private note", AdjectiveSensitivity::Restricted),
    ]
    .map(|(content, sensitivity)| {
        let mut frame = CaptureFrame::new(
            content,
            CaptureChannel::Typed,
            "tiers",
            LatticeAnchor::udc("000"),
            "projection-row-ids",
            "test-v1",
        );
        frame.sensitivity = sensitivity;
        if sensitivity == AdjectiveSensitivity::Normal {
            frame.exportability = AdjectiveExportability::Public;
        }
        coordinator.capture(&handle, frame, NOW).unwrap()
    });
    (coordinator, handle, normal, private)
}

#[test]
fn believed_scope_row_ids_exclude_private_and_secret() {
    let (coordinator, handle, normal, _private) = estate_with_tiers();
    let projection = DrawerMapping::default()
        .export(&coordinator, &handle, NOW, VaultExportScope::Believed)
        .unwrap();

    assert_eq!(
        projection.drawer_id_by_lineage,
        HashMap::from([(normal.lineage_id, normal.id)])
    );
}

#[test]
fn including_private_scope_row_ids_exclude_secret() {
    let (coordinator, handle, normal, private) = estate_with_tiers();
    let projection = DrawerMapping::default()
        .export(&coordinator, &handle, NOW, VaultExportScope::BelievedIncludingPrivate)
        .unwrap();

    assert_eq!(
        projection.drawer_id_by_lineage,
        HashMap::from([
            (normal.lineage_id, normal.id),
            (private.lineage_id, private.id),
        ])
    );
}
