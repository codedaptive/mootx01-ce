//! Tier enforcement on export: through the Obsidian adapter and through the exchange write side.

use std::sync::{Arc, Mutex};

use vault_kit::{DrawerMapping, VaultAdapter, VaultBridge, VaultExportScope};

use super::support::{all_markdown, bridge, capture_tier_corpus, open_one, temp_vault, NOW};
use crate::common::TempPath;

// MARK: - Tier enforcement on export

#[test]
fn default_scope_enforces_tiers() {
    let (coord, handle) = open_one();
    let coord = Arc::new(Mutex::new(coord));
    capture_tier_corpus(&coord.lock().unwrap(), &handle);
    let vault = temp_vault("default");

    let report = bridge(&coord)
        .export(&handle, vault.path(), NOW, VaultExportScope::Believed, None)
        .expect("export");

    assert_eq!(report.notes_exported, 2);
    assert_eq!(report.excluded_private_tier, 1);
    assert_eq!(report.excluded_secret_tier, 1);
    assert_eq!(report.scope, VaultExportScope::Believed);

    let exported = all_markdown(vault.path());
    // Elevated is Normal tier. Its silent exclusion by the evaluator's implicit
    // `Normal` ceiling must never happen.
    assert!(exported.contains("normal note"));
    assert!(exported.contains("elevated note"));
    assert!(!exported.contains("restricted note"));
    assert!(!exported.contains("secret note"));
}

#[test]
fn explicit_scope_includes_private_tier_never_secret() {
    let (coord, handle) = open_one();
    let coord = Arc::new(Mutex::new(coord));
    capture_tier_corpus(&coord.lock().unwrap(), &handle);
    let vault = temp_vault("private");

    let report = bridge(&coord)
        .export(&handle, vault.path(), NOW, VaultExportScope::BelievedIncludingPrivate, None)
        .expect("export");

    assert_eq!(report.notes_exported, 3);
    assert_eq!(report.excluded_private_tier, 0);
    assert_eq!(report.excluded_secret_tier, 1);

    let exported = all_markdown(vault.path());
    assert!(exported.contains("restricted note"));
    assert!(!exported.contains("secret note"));
}

#[test]
fn secret_never_exports_under_any_scope() {
    let (coord, handle) = open_one();
    let coord = Arc::new(Mutex::new(coord));
    capture_tier_corpus(&coord.lock().unwrap(), &handle);

    for scope in VaultExportScope::all_cases() {
        let vault = temp_vault(scope.as_str());
        bridge(&coord)
            .export(&handle, vault.path(), NOW, *scope, None)
            .expect("export");
        assert!(
            !all_markdown(vault.path()).contains("secret note"),
            "secret-tier content leaked under scope {}",
            scope.as_str()
        );
    }
}

#[test]
fn bridge_export_through_exchange_write_side_enforces_tiers_and_writes_receipt() {
    let (coord, handle) = open_one();
    let coord = Arc::new(Mutex::new(coord));
    capture_tier_corpus(&coord.lock().unwrap(), &handle);
    let out_dir = TempPath::dir("vk-export-01-bridge");
    let out = out_dir.path().join("estate.json");

    let bridge = VaultBridge::new(
        Arc::clone(&coord),
        Box::new(vault_kit::ExchangeAdapter::new()),
        DrawerMapping::new("tier-tests", "test-v1"),
    );
    let report = bridge
        .export(&handle, &out, NOW, VaultExportScope::Believed, None)
        .expect("export");

    // The tier partition flowed through unchanged.
    assert_eq!(report.notes_exported, 2);
    assert_eq!(report.excluded_private_tier, 1);
    assert_eq!(report.excluded_secret_tier, 1);

    // The written document carries no excluded-tier content anywhere and
    // decodes through the adapter's own read side.
    let document = std::fs::read_to_string(&out).expect("read document");
    assert!(document.contains("normal note"));
    assert!(document.contains("elevated note"));
    assert!(!document.contains("restricted note"));
    assert!(!document.contains("secret note"));
    let reread = vault_kit::ExchangeAdapter::new()
        .to_ir(&out)
        .expect("re-read through read side");
    assert_eq!(reread.len(), 2);

    let receipts = coord
        .lock()
        .unwrap()
        .diary_entries(&handle, VaultBridge::RECEIPT_AGENT_NAME, 10)
        .expect("read receipts");
    assert_eq!(receipts.len(), 1);
    assert!(receipts[0].entry.contains("\"operation\":\"vault-export\""));
    assert!(receipts[0].entry.contains("\"notesExported\":2"));
}
