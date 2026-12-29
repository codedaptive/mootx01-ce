//! The vault-class mark (LocusKit operational bit 30, rulings J2 A and V1 A):
//!
//! - import: every drawer a vault import captures carries bit 30 and not bit 18
//!   (the reserved locked zone), a re-import (an update of the same lineage)
//!   included, so the Jev gate's vault-class leg holds (the gate's refusal of a
//!   vault-class drawer is GeniusLocusKit's `fact_qualification_workflow`
//!   source-access tests).
//! - backfill: drawers that match LocusKit's vault-import rule
//!   (`locus_kit::vault_import_rule`: `ImportedFile` channel, any actor but the
//!   JSON and palace importers', the note-supplied actor of a moot-exported note
//!   included) gain bit 30 and no other bit; bit 18 is untouched on every drawer
//!   (ruling R2 A); a JSON-import drawer, a palace-import drawer, an MCP-filed
//!   drawer and an already-marked one are left alone; a second run changes
//!   nothing.
//!
//! In-memory fixture estates only.

use std::sync::{Arc, Mutex};

use corpus_kit::corpus::EmbeddingModelConfig;
use genius_locus_kit::{
    estate_database_classifier::{classify, EstateDatabaseState},
    handle::EstateHandle, EstateCoordinator, EstateKind, EstateLifetime, EstateProvisionParams, SyncMode,
};
use locus_kit::{
    drawer_operational::{CaptureChannel, DrawerFeatureFlags},
    drawer_store::DrawerStore,
    drawer_store_inmemory::InMemoryDrawerStore,
    estate_types::{LatticeAnchor, OwnerCredentials},
    frames::CaptureFrame,
};
use persistence_kit::{inmemory::InMemoryStorage, storage::Storage, TypedValue};
use uuid::Uuid;
use vault_kit::{drawer_mapping::DEFAULT_ADDED_BY, DrawerMapping, ObsidianAdapter, VaultBridge};

use crate::common;
use common::TempPath;

/// Fixed timestamp in milliseconds-since-epoch for determinism.
const NOW: i64 = 1_790_000_000_000;
const VAULT_CLASS: i64 = DrawerFeatureFlags::IS_VAULT_CLASS;
const LOCKED_ZONE: i64 = DrawerFeatureFlags::IS_LOCKED_ZONE;

/// A provisioned GLK estate over in-memory storage, with that storage.
fn estate() -> (EstateCoordinator, EstateHandle, Arc<dyn Storage>) {
    let storage: Arc<InMemoryStorage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let new_database = match classify(storage.as_ref()) {
        Ok(EstateDatabaseState::New(token)) => token,
        other => panic!("a never-opened storage is new, got {other:?}"),
    };
    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::with_storage(Arc::clone(&storage), NOW, None).expect("store"));
    let storage: Arc<dyn Storage> = storage;
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .provision(
            new_database,
            store,
            Arc::clone(&storage),
            None,
            OwnerCredentials::new("vault-class-tests"),
            EstateProvisionParams {
                estate_name: "Vault Class".to_string(),
                kind: EstateKind::Glk,
                zoom_window_low: 0,
                zoom_window_high: 999,
                framework_profile: "Test".to_string(),
                sync_mode: SyncMode::None,
                lifetime: EstateLifetime::Ephemeral,
            },
            vec![EmbeddingModelConfig::Deterministic],
        )
        .expect("provision");
    (coord, handle, storage)
}

/// Every stored drawer row's `addedBy` and operational bitmap, read straight
/// from the row store (the backfill writes there), in row-store order.
fn stored_bitmaps(storage: &Arc<dyn Storage>) -> Vec<(String, i64)> {
    storage
        .row_store()
        .query("drawers", None, &[], None, None)
        .unwrap()
        .into_iter()
        .filter_map(|row| {
            let Some(TypedValue::Text(added_by)) = row.get("addedBy") else { return None };
            match row.get("operationalBitmap") {
                Some(TypedValue::Bitmap(value)) | Some(TypedValue::Int(value)) => Some((added_by.clone(), *value)),
                _ => None,
            }
        })
        .collect()
}

/// A vault directory holding one note. The guard removes it when dropped.
fn one_note_vault(text: &str) -> TempPath {
    let vault = TempPath::dir("vault-class");
    let note = vault.path().join("Notes/Alpha.md");
    std::fs::create_dir_all(note.parent().unwrap()).expect("mkdir");
    std::fs::write(&note, format!("---\nroom: research\n---\n{text}\n")).expect("write note");
    vault
}

#[test]
fn every_drawer_a_vault_import_captures_carries_the_vault_class_bit_a_reimport_included() {
    let (coord, handle, storage) = estate();
    let coord = Arc::new(Mutex::new(coord));
    let vault = one_note_vault("The alpha project notes.");
    VaultBridge::new(Arc::clone(&coord), Box::new(ObsidianAdapter::new()), DrawerMapping::default())
        .import_vault(vault.path(), &handle, NOW, None, genius_locus_kit::EncodeSpeed::Foreground)
        .expect("import");
    let vault_rows = |rows: Vec<(String, i64)>| -> Vec<(String, i64)> {
        rows.into_iter().filter(|(added_by, _)| added_by == DEFAULT_ADDED_BY).collect()
    };
    let rows = vault_rows(stored_bitmaps(&storage));
    assert_eq!(rows.len(), 1);
    let (added_by, bitmap) = &rows[0];
    assert_eq!(added_by, DEFAULT_ADDED_BY);
    assert_eq!(bitmap & 0x3F, CaptureChannel::ImportedFile.raw_value());
    assert_ne!(bitmap & VAULT_CLASS, 0, "the imported drawer is vault-class");
    assert_eq!(bitmap & LOCKED_ZONE, 0, "bit 18 is the reserved locked zone, not the mark");

    std::fs::write(vault.path().join("Notes/Alpha.md"), "---\nroom: research\n---\nThe alpha project notes, revised.\n").unwrap();
    VaultBridge::new(Arc::clone(&coord), Box::new(ObsidianAdapter::new()), DrawerMapping::default())
        .import_vault(vault.path(), &handle, NOW + 100_000, None, genius_locus_kit::EncodeSpeed::Foreground)
        .expect("reimport");
    let rows = vault_rows(stored_bitmaps(&storage));
    assert!(rows.len() >= 2);
    assert!(rows.iter().all(|(_, bitmap)| bitmap & VAULT_CLASS != 0 && bitmap & LOCKED_ZONE == 0), "every vault-imported row: {rows:?}");
}

#[test]
fn the_backfill_marks_only_drawers_the_vault_import_rule_matches_leaves_bit_18_and_a_second_run_changes_nothing() {
    let (coord, handle, storage) = estate();
    let capture = |content: &str, channel: CaptureChannel, added_by: &str, flags: i64| {
        let mut frame = CaptureFrame::new(content, channel, "fixtures", LatticeAnchor::udc("000"), added_by, "fixture-model");
        frame.feature_flags = flags;
        coord.capture(&handle, frame, NOW).expect("capture");
    };
    capture("an earlier vault note", CaptureChannel::ImportedFile, DEFAULT_ADDED_BY, 0);
    capture("an earlier note from a moot-exported vault", CaptureChannel::ImportedFile, "claude", 0);
    capture("a JSON-imported record", CaptureChannel::ImportedFile, "jsonimportbridge-import", 0);
    capture("a palace-imported drawer", CaptureChannel::ImportedFile, "palacebridge-import", 0);
    capture("filed by an agent", CaptureChannel::Typed, DEFAULT_ADDED_BY, 0);
    capture("a vault note already marked", CaptureChannel::ImportedFile, DEFAULT_ADDED_BY,
            VAULT_CLASS | DrawerFeatureFlags::HAS_LINKS);
    // A vault note carrying bit 18: it gains bit 30 and keeps bit 18.
    capture("a vault note marked on bit 18", CaptureChannel::ImportedFile, "vault-author",
            LOCKED_ZONE | DrawerFeatureFlags::HAS_LINKS);
    // A JSON record carrying bit 18: not vault import, so nothing changes.
    capture("a JSON record with bit 18", CaptureChannel::ImportedFile, "jsonimportbridge-import", LOCKED_ZONE);
    let before = stored_bitmaps(&storage);
    assert!(before.iter().any(|(a, b)| a == "vault-author" && b & LOCKED_ZONE != 0));

    assert_eq!(vault_kit::vault_class_marker::backfill(storage.as_ref()).unwrap(), 3);
    let after = stored_bitmaps(&storage);
    assert_eq!(after.len(), before.len());
    for ((added_by, old), (_, new)) in before.iter().zip(&after) {
        let vault_import = locus_kit::vault_import_rule::matches(*old, Some(added_by));
        // A vault import gains bit 30; every other bit (bit 18 included) and
        // every other drawer is unchanged.
        assert_eq!(*new, if vault_import { old | VAULT_CLASS } else { *old }, "{added_by}");
    }
    let marked = |rows: &[(String, i64)]| rows.iter().find(|(a, _)| a == "vault-author").map(|(_, b)| *b);
    assert_eq!(marked(&after), marked(&before).map(|b| b | VAULT_CLASS), "bit 18 stays set");
    assert_eq!(vault_kit::vault_class_marker::backfill(storage.as_ref()).unwrap(), 0);
    assert_eq!(stored_bitmaps(&storage), after);
}
