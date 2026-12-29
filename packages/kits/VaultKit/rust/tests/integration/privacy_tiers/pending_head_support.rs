//! The pending-head setup the refused-update tests share; a second support file because one would pass 150 lines.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use genius_locus_kit::{coordinator::EstateCoordinator, handle::EstateHandle};
use locus_kit::{
    adjectives::State, drawer::Drawer, drawer_store::DrawerStore,
    drawer_store_inmemory::InMemoryDrawerStore, estate_types::OwnerCredentials,
};
use persistence_kit::{inmemory::InMemoryStorage, Column, Storage, StoragePredicate, TypedValue};
use uuid::Uuid;
use vault_kit::{ImportReport, VaultKitError};

use super::support::{bridge, temp_vault, write_note, NOW};
use crate::common::TempPath;

/// `open_one` over a storage the test holds, so a stored drawer's bitmap can be written
/// through `row_store()`. Same shape as `open_on_held_storage` in GeniusLocusKit's
/// `capture_batch_parity.rs`. `open_one` itself is unchanged.
fn open_one_on_held_storage() -> (EstateCoordinator, EstateHandle, Arc<dyn Storage>) {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let shared: Arc<dyn Storage> = storage.clone();
    let store: Arc<dyn DrawerStore> = Arc::new(
        InMemoryDrawerStore::with_storage(storage, NOW, None).expect("InMemoryDrawerStore::with_storage"),
    );
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .open(store, OwnerCredentials::new("vk-tier-tests"), 0, 100)
        .expect("open");
    (coord, handle, shared)
}

/// Sets a stored drawer's adjective state to Pending. The low six bits carry the state's raw
/// value and the upper bits are kept. The same write as `make_pending` in GeniusLocusKit's
/// `capture_batch_parity.rs`.
fn make_head_pending(storage: &Arc<dyn Storage>, drawer: &Drawer) {
    storage
        .row_store()
        .update(
            "drawers",
            BTreeMap::from([(
                "adjectiveBitmap".to_string(),
                TypedValue::Bitmap((drawer.adjective_bitmap & !63) | State::Pending.raw_value()),
            )]),
            &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(drawer.id.clone())),
        )
        .expect("make the head pending");
}

/// Every drawer in the estate, tombstoned rows included.
pub(super) fn all_drawers(coord: &EstateCoordinator, handle: &EstateHandle) -> Vec<Drawer> {
    coord.all_drawers(handle).expect("all_drawers")
}

pub(super) struct PendingHeadFixture {
    pub(super) coord: Arc<Mutex<EstateCoordinator>>,
    pub(super) handle: EstateHandle,
    vault: TempPath,
    pub(super) lineage_id: Uuid,
}

pub(super) fn pending_head_fixture(tag: &str) -> PendingHeadFixture {
    let (coord, handle, storage) = open_one_on_held_storage();
    let coord = Arc::new(Mutex::new(coord));
    let vault = temp_vault(tag);
    write_note(vault.path(), "research/arrival.md", "---\nroom: research\n---\nv1\n");
    let report = bridge(&coord)
        .import_vault(vault.path(), &handle, NOW, None, genius_locus_kit::EncodeSpeed::Foreground)
        .expect("first import");
    assert_eq!(report.drawers_written, 1, "fixture: the first import writes the arrival note");

    let head: Drawer = all_drawers(&coord.lock().unwrap(), &handle)
        .into_iter()
        .find(|d| d.content.trim() == "v1")
        .expect("fixture: the first import stores the arrival note");
    make_head_pending(&storage, &head);

    let readback = all_drawers(&coord.lock().unwrap(), &handle)
        .into_iter()
        .find(|d| d.id == head.id)
        .expect("fixture: the head is stored");
    assert_eq!(
        readback.adjective_bitmap & 63,
        State::Pending.raw_value(),
        "fixture: the head must read back as pending before the re-import"
    );

    PendingHeadFixture {
        coord,
        handle,
        vault,
        lineage_id: head.lineage_id,
    }
}

/// Import 2 of the shared vector: `research/arrival.md` with body "v2", an update onto the
/// pending head, plus a new `research/second.md`.
pub(super) fn reimport_onto_pending(fx: &mut PendingHeadFixture) -> Result<ImportReport, VaultKitError> {
    write_note(fx.vault.path(), "research/arrival.md", "---\nroom: research\n---\nv2\n");
    write_note(
        fx.vault.path(),
        "research/second.md",
        "---\nroom: research\n---\nthe second note arrives.\n",
    );
    bridge(&fx.coord).import_vault(
        fx.vault.path(),
        &fx.handle,
        NOW,
        None,
        genius_locus_kit::EncodeSpeed::Foreground,
    )
}
