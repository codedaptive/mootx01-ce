//! Hint-drawer export: hint drawers (AI_Charter_Hint room) are normal drawers —
//! they export and import like any other drawer. A provisioned estate with 7 hint
//! drawers + 1 user note exports 8 notes; the AI_Charter_Hint room folder appears
//! in the vault tree; importing into a fresh estate writes all 8 drawers.
//!
//! An integration test: provisioning mounts a real `CorpusContentEngine`
//! (`EmbeddingModelConfig::Deterministic`). The provenance tests that open a plain
//! estate are in `charter_and_provenance/*.rs`, beside this file; the helpers both
//! files use are in `tests/charter_support.rs`.

use std::{path::PathBuf, sync::{Arc, Mutex}};

use corpus_kit::corpus::EmbeddingModelConfig;
use genius_locus_kit::{
    coordinator::{EstateCoordinator, EstateKind, EstateLifetime, EstateProvisionParams, SyncMode},
    estate_database_classifier::{classify, EstateDatabaseState},
    handle::EstateHandle,
    NewEstateDatabase,
};
use locus_kit::{
    default_wings::{HINT_ROOM, DEFAULT_WINGS},
    drawer_operational::CaptureChannel,
    drawer_store::DrawerStore,
    drawer_store_inmemory::InMemoryDrawerStore,
    estate_types::{LatticeAnchor, OwnerCredentials},
    frames::CaptureFrame,
};
use persistence_kit::{inmemory::InMemoryStorage, storage::Storage};
use uuid::Uuid;
use vault_kit::{DrawerMapping, ObsidianAdapter, VaultAdapter, VaultExportScope};
use vault_kit::drawer_mapping::resolve_drawer_node_names;

use crate::charter_support::{bridge, current_drawers, open_simple, temp_vault, walkdir_all, NOW};

// ─────────────────────────────────────────────────────────────────
// Helpers
// ─────────────────────────────────────────────────────────────────

/// Create what `provision` needs: the classifier's token for the new storage
/// (minted before the store is built on it), the DrawerStore and the Storage.
/// The same `InMemoryStorage` backs both the LocusKit store and the GLK sub-stores.
fn make_stores() -> (NewEstateDatabase, Arc<dyn DrawerStore>, Arc<dyn Storage>) {
    let storage: Arc<InMemoryStorage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let new_database = match classify(storage.as_ref()) {
        Ok(EstateDatabaseState::New(token)) => token,
        other => panic!("a never-opened storage is new, got {other:?}"),
    };
    let store = Arc::new(
        InMemoryDrawerStore::with_storage(Arc::clone(&storage), NOW, None)
            .expect("InMemoryDrawerStore::with_storage"),
    );
    (new_database, store as Arc<dyn DrawerStore>, storage as Arc<dyn Storage>)
}

/// Standard GLK provision params.
fn glk_params(name: &str) -> EstateProvisionParams {
    EstateProvisionParams {
        estate_name: name.to_string(),
        kind: EstateKind::Glk,
        zoom_window_low: 0,
        zoom_window_high: 999,
        framework_profile: "Test".to_string(),
        sync_mode: SyncMode::None,
        lifetime: EstateLifetime::Ephemeral,
    }
}

/// Provision a GLK estate — seeds 7 default wings each with an AI_Charter_Hint drawer.
fn provision_estate(name: &str) -> (EstateCoordinator, EstateHandle) {
    let (new_database, store, storage) = make_stores();
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .provision(
            new_database,
            store,
            storage,
            None,
            OwnerCredentials::new(name),
            glk_params(name),
            vec![EmbeddingModelConfig::Deterministic],
        )
        .expect("provision");
    (coord, handle)
}

// ─────────────────────────────────────────────────────────────────
// Hint-drawer export: hint drawers ARE included in vault export
// ─────────────────────────────────────────────────────────────────

/// Hint drawers (AI_Charter_Hint room) are normal drawers — they export to the
/// vault alongside user-content drawers. A provisioned estate with 7 hint drawers
/// + 1 user note must export exactly 8 NoteIR entries. The AI_Charter_Hint
///   folder must appear in the vault tree. Importing into a fresh estate writes
///   all 8 drawers.
#[test]
fn export_includes_hint_drawers_as_normal_entries() {
    let expected_wing_count = DEFAULT_WINGS.len(); // 7
    let expected_total = expected_wing_count + 1;  // 7 hints + 1 user note

    // --- Source estate: provisioned so 7 hint drawers are seeded. ---
    let (coord1, handle1) = provision_estate("hint-source");

    // Capture one user-content drawer alongside the 7 hint drawers.
    let user_frame = CaptureFrame::new(
        "A regular user note for hint-export test.",
        CaptureChannel::Typed,
        "notes",
        LatticeAnchor::udc("000"),
        "hint-prov-test",
        "test-v1",
    );
    coord1
        .capture(&handle1, user_frame, NOW)
        .expect("capture user note");

    // Export: all believed drawers including hints.
    let vault = temp_vault("hint-export");
    let mapping = DrawerMapping::new("hint-prov-test", "test-v1");
    let projection = mapping
        .export(&coord1, &handle1, NOW, VaultExportScope::Believed)
        .expect("mapping.export");

    // All 8 drawers (7 hints + 1 user note) must be in the projection.
    assert_eq!(
        projection.notes.len(),
        expected_total,
        "hint-export: projection must contain {} entries (7 hint drawers + 1 user note); got {}",
        expected_total,
        projection.notes.len()
    );

    // Write vault to disk via ObsidianAdapter.
    let adapter = ObsidianAdapter::new();
    adapter
        .from_ir(&projection.notes, vault.path())
        .expect("adapter.from_ir");

    // The AI_Charter_Hint room folder must appear in the vault tree (hint drawers
    // are normal — they export under their wing/<room>/<slug>.md path).
    let vault_entries = walkdir_all(vault.path());
    let hint_entries: Vec<&PathBuf> = vault_entries
        .iter()
        .filter(|p| p.components().any(|c| c.as_os_str() == HINT_ROOM))
        .collect();
    assert!(
        !hint_entries.is_empty(),
        "hint-export: vault must contain AI_Charter_Hint folder/files (hint drawers export normally); found entries: {:?}",
        walkdir_all(vault.path())
    );

    let (coord2, handle2) = open_simple("hint-target");
    let coord2 = Arc::new(Mutex::new(coord2));
    let import_report = bridge(&coord2)
        .import_vault(vault.path(), &handle2, NOW, None, genius_locus_kit::EncodeSpeed::Foreground)
        .expect("import_vault");

    // All 8 drawers must be written (hints are not filtered on import either).
    assert_eq!(
        import_report.drawers_written,
        expected_total,
        "hint-import: all {} drawers (7 hints + 1 user note) must be written into the fresh estate",
        expected_total
    );

    let recalled = current_drawers(&coord2.lock().unwrap(), &handle2);
    let names = resolve_drawer_node_names(&coord2.lock().unwrap(), &handle2, &recalled);
    let hint_recalled: Vec<_> = recalled
        .iter()
        .filter(|d| names.get(&d.parent_node_id).map(|(_, r)| r.as_str()) == Some(HINT_ROOM))
        .collect();
    assert_eq!(
        hint_recalled.len(),
        expected_wing_count,
        "hint-import: {} hint drawers must appear in recall (normal drawers); got {}",
        expected_wing_count,
        hint_recalled.len()
    );
}
