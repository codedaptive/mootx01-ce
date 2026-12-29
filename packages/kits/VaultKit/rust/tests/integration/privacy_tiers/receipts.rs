//! The audit receipt each export and import run writes to the estate diary.

use std::sync::{Arc, Mutex};

use locus_kit::diary_operational::{DiaryActorClass, DiaryEventClass, DiarySeverity};
use vault_kit::{VaultBridge, VaultExportScope};

use super::support::{bridge, capture_tier_corpus, open_one, temp_vault, write_note, NOW};

// MARK: - Receipts

#[test]
fn export_writes_exactly_one_receipt_with_counts_and_now() {
    let (coord, handle) = open_one();
    let coord = Arc::new(Mutex::new(coord));
    capture_tier_corpus(&coord.lock().unwrap(), &handle);
    let vault = temp_vault("receipt-export");

    bridge(&coord)
        .export(&handle, vault.path(), NOW, VaultExportScope::Believed, None)
        .expect("export");

    let receipts = coord
        .lock()
        .unwrap()
        .diary_entries(&handle, VaultBridge::RECEIPT_AGENT_NAME, 10)
        .expect("read receipts");
    assert_eq!(receipts.len(), 1);
    let receipt = &receipts[0];
    // `filed_at` is epoch MILLISECONDS, the same unit the bridge is handed —
    // the receipt is stamped with `now` verbatim, no conversion. Dividing here
    // would file every receipt as a 1970 record.
    assert_eq!(receipt.filed_at, NOW);
    assert_eq!(receipt.topic, "vault-receipt");
    assert!(receipt.entry.contains("\"operation\":\"vault-export\""));
    assert!(receipt.entry.contains("\"scope\":\"believed\""));
    assert!(receipt.entry.contains("\"notesExported\":2"));
    assert!(receipt.entry.contains("\"excludedSecretTier\":1"));
    assert!(receipt.entry.contains("\"excludedPrivateTier\":1"));
    // Spec § 5.6 decode: migration event, info severity, migration-tool actor.
    assert_eq!(receipt.event_class(), DiaryEventClass::Migration);
    assert_eq!(receipt.severity(), DiarySeverity::Info);
    assert_eq!(receipt.actor_class(), DiaryActorClass::MigrationTool);
}

#[test]
fn import_writes_exactly_one_receipt_with_counts() {
    let (coord, handle) = open_one();
    let coord = Arc::new(Mutex::new(coord));
    let vault = temp_vault("receipt-import");
    write_note(
        vault.path(),
        "research/arrival.md",
        "---\nroom: research\n---\nA note that arrives.\n",
    );

    bridge(&coord)
        .import_vault(vault.path(), &handle, NOW, None, genius_locus_kit::EncodeSpeed::Foreground)
        .expect("import");

    let receipts = coord
        .lock()
        .unwrap()
        .diary_entries(&handle, VaultBridge::RECEIPT_AGENT_NAME, 10)
        .expect("read receipts");
    assert_eq!(receipts.len(), 1);
    let receipt = &receipts[0];
    // Epoch MILLISECONDS — see the export receipt test above.
    assert_eq!(receipt.filed_at, NOW);
    // Receipt era guard: a millisecond-magnitude stamp lands in the current
    // era. A seconds-valued one (~1.7e9 ms) would read as January 1970.
    assert!(
        receipt.filed_at > 1_672_531_200_000,
        "receipt filed_at {} predates 2023 — it is being filed as a 1970 record",
        receipt.filed_at
    );
    assert!(receipt.entry.contains("\"operation\":\"vault-import\""));
    assert!(receipt.entry.contains("\"drawersWritten\":1"));
    assert!(receipt.entry.contains("\"drawersUpdated\":0"));
    assert!(receipt.entry.contains("\"itemsSkipped\":0"));
    assert_eq!(receipt.event_class(), DiaryEventClass::Migration);
}

#[test]
fn import_receipt_carries_drawers_skipped_partial_write() {
    let (coord, handle) = open_one();
    let coord = Arc::new(Mutex::new(coord));
    let vault = temp_vault("receipt-import-partial-write");
    write_note(
        vault.path(),
        "research/arrival.md",
        "---\nroom: research\n---\nA note that arrives.\n",
    );

    bridge(&coord)
        .import_vault(vault.path(), &handle, NOW, None, genius_locus_kit::EncodeSpeed::Foreground)
        .expect("import");

    let receipts = coord
        .lock()
        .unwrap()
        .diary_entries(&handle, VaultBridge::RECEIPT_AGENT_NAME, 10)
        .expect("read receipts");
    assert_eq!(receipts.len(), 1);
    let receipt = &receipts[0];
    assert!(
        receipt.entry.contains("\"drawersSkippedPartialWrite\":0"),
        "receipt lacks drawersSkippedPartialWrite: {}",
        receipt.entry
    );
    assert!(
        receipt
            .entry
            .contains("\"tunnelsCreated\":0,\"drawersSkippedPartialWrite\":0,\"occurredAt\":\""),
        "receipt lacks the Swift key order between tunnelsCreated and occurredAt: {}",
        receipt.entry
    );
}

#[test]
fn receipts_accumulate_per_run() {
    let (coord, handle) = open_one();
    let coord = Arc::new(Mutex::new(coord));
    capture_tier_corpus(&coord.lock().unwrap(), &handle);

    for i in 0..2 {
        let vault = temp_vault(&format!("accumulate-{i}"));
        bridge(&coord)
            .export(&handle, vault.path(), NOW, VaultExportScope::Believed, None)
            .expect("export");
    }

    let receipts = coord
        .lock()
        .unwrap()
        .diary_entries(&handle, VaultBridge::RECEIPT_AGENT_NAME, 10)
        .expect("read receipts");
    assert_eq!(receipts.len(), 2);
}
