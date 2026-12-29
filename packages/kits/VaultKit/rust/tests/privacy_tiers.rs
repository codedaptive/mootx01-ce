// codechi:test rit
//! Privacy tiers on KG facts in the export projection (S-526 item 5): each fact passes the
//! export tier rules on its own, under every export scope. The estate is in memory and no
//! file is written.
//!
//! The tier tests that export to or import from a real temp vault directory are the
//! integration program's `privacy_tiers.rs`.

use std::sync::Arc;

use genius_locus_kit::{coordinator::EstateCoordinator, handle::EstateHandle};
use locus_kit::{
    adjectives::{AdjectiveExportability, AdjectiveSensitivity},
    drawer::Drawer,
    drawer_operational::CaptureChannel,
    drawer_store::DrawerStore,
    drawer_store_inmemory::InMemoryDrawerStore,
    estate_types::{LatticeAnchor, OwnerCredentials},
    frames::{CaptureFrame, MutationKind},
    kg_fact::KGFact,
};
use vault_kit::{DrawerMapping, VaultExportScope};

/// Fixed operation instant (ms) so captures and facts carry deterministic stamps.
const NOW: i64 = 1_765_000_000_000;

fn open_one_with_store() -> (EstateCoordinator, EstateHandle, Arc<dyn DrawerStore>) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::new(NOW, None).expect("InMemoryDrawerStore::new"));
    let handle = coord
        .open(store.clone(), OwnerCredentials::new("vk-tier-tests"), 0, 100)
        .expect("open");
    (coord, handle, store)
}

/// S-526 item 5: each KG fact must independently pass the export tier rules.
fn assert_fact_tiers_on_export(scope: VaultExportScope) {
    // Normal sensitivity and private exportability, with active state.
    const NORMAL_PRIVATE: i64 = (0 << 6) | (0 << 12);
    // Restricted sensitivity and public exportability, with active state.
    const RESTRICTED_PUBLIC: i64 = (32 << 6) | (32 << 12);
    // Secret sensitivity and private exportability, with active state.
    const SECRET_PRIVATE: i64 = (48 << 6) | (0 << 12);

    let (coord, handle, store) = open_one_with_store();
    let drawers: Vec<Drawer> = [
        "fact tiers tag drawer",
        "fact tiers control kind",
        "fact tiers restricted kind",
        "fact tiers secret kind",
        "fact tiers private kind",
    ]
    .into_iter()
    .map(|content| {
        let mut frame = CaptureFrame::new(
            content,
            CaptureChannel::Typed,
            "facttiers",
            LatticeAnchor::udc("000"),
            "tier-tests",
            "test-v1",
        );
        frame.sensitivity = AdjectiveSensitivity::Normal;
        frame.exportability = AdjectiveExportability::Public;
        coord.capture(&handle, frame, NOW).expect("capture")
    })
    .collect();

    if scope == VaultExportScope::Confirmed {
        for drawer in &drawers {
            coord
                .mutate_at(&handle, &drawer.id, MutationKind::Confirm, None, NOW)
                .expect("confirm");
        }
    }

    coord
        .add_kg_fact(&handle, "tag:ft-normal-public", "tagged", "true", &drawers[0].id, NOW / 1000)
        .expect("file public tag");
    coord
        .add_kg_fact(&handle, "record:kind", "is", "ftcontrolkind", &drawers[1].id, NOW / 1000)
        .expect("file control kind");

    let facts = [
        ("ft-normal-private", "tag:ft-normal-private", "tagged", "true", 0, NORMAL_PRIVATE, AdjectiveSensitivity::Normal, AdjectiveExportability::Private),
        ("ft-restricted", "tag:ft-restricted", "tagged", "true", 0, RESTRICTED_PUBLIC, AdjectiveSensitivity::Restricted, AdjectiveExportability::Public),
        ("ft-secret", "tag:ft-secret", "tagged", "true", 0, SECRET_PRIVATE, AdjectiveSensitivity::Secret, AdjectiveExportability::Private),
        ("ft-restricted-kind", "record:kind", "is", "ftrestrictedkind", 2, RESTRICTED_PUBLIC, AdjectiveSensitivity::Restricted, AdjectiveExportability::Public),
        ("ft-secret-kind", "record:kind", "is", "ftsecretkind", 3, SECRET_PRIVATE, AdjectiveSensitivity::Secret, AdjectiveExportability::Private),
        ("ft-private-kind", "record:kind", "is", "ftprivatekind", 4, NORMAL_PRIVATE, AdjectiveSensitivity::Normal, AdjectiveExportability::Private),
    ];
    for (id, subject, predicate, object, drawer_index, bitmap, _, _) in &facts {
        let mut fact = KGFact::new(
            (*id).to_owned(),
            (*subject).to_owned(),
            (*predicate).to_owned(),
            (*object).to_owned(),
            drawers[*drawer_index].id.clone(),
            NOW / 1000,
        );
        fact.adjective_bitmap = *bitmap;
        store.add_kg_fact(&fact).expect("file stricter fact");
    }

    let recalled = coord.recall_kg_facts(&handle).expect("recall facts");
    for (id, _, _, _, drawer_index, _, sensitivity, exportability) in &facts {
        let fact = recalled.iter().find(|fact| fact.id == *id).expect("stored fact is recalled");
        assert_eq!(fact.adjective_sensitivity(), *sensitivity, "fact {id}");
        assert_eq!(fact.exportability(), *exportability, "fact {id}");
        assert_eq!(fact.source_drawer_id, drawers[*drawer_index].id, "fact {id}");
    }

    let projection = DrawerMapping::new("tier-tests", "test-v1")
        .export(&coord, &handle, NOW, scope)
        .expect("export");
    assert_eq!(projection.notes.len(), 5);
    let note = |index: usize| {
        projection.notes.iter().find(|note| note.moot_id == Some(drawers[index].lineage_id)).expect("drawer note")
    };
    let (tags, restricted_kind, private_kind) = match scope {
        VaultExportScope::Believed => (vec!["ft-normal-private", "ft-normal-public"], "note", "ftprivatekind"),
        VaultExportScope::BelievedIncludingPrivate => (vec!["ft-normal-private", "ft-normal-public", "ft-restricted"], "ftrestrictedkind", "ftprivatekind"),
        VaultExportScope::Exportable => (vec!["ft-normal-public"], "note", "note"),
        VaultExportScope::Confirmed => (vec!["ft-normal-private", "ft-normal-public"], "note", "ftprivatekind"),
        VaultExportScope::Unconfirmed => (vec!["ft-normal-private", "ft-normal-public"], "note", "ftprivatekind"),
    };
    assert_eq!(note(0).tags, tags);
    assert_eq!(note(1).kind, "ftcontrolkind");
    assert_eq!(note(2).kind, restricted_kind);
    assert_eq!(note(3).kind, "note");
    assert_eq!(note(4).kind, private_kind);
}

#[test]
fn fact_tiers_on_export_believed() {
    assert_fact_tiers_on_export(VaultExportScope::Believed);
}

#[test]
fn fact_tiers_on_export_believed_including_private() {
    assert_fact_tiers_on_export(VaultExportScope::BelievedIncludingPrivate);
}

#[test]
fn fact_tiers_on_export_exportable() {
    assert_fact_tiers_on_export(VaultExportScope::Exportable);
}

#[test]
fn fact_tiers_on_export_confirmed() {
    assert_fact_tiers_on_export(VaultExportScope::Confirmed);
}

#[test]
fn fact_tiers_on_export_unconfirmed() {
    assert_fact_tiers_on_export(VaultExportScope::Unconfirmed);
}
