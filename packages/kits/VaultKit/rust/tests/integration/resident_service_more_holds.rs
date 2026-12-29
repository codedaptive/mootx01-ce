use std::collections::HashSet;
use locus_kit::adjectives::AdjectiveExportability;
use uuid::Uuid;
use vault_kit::{test_seams::{MemoryVault, ResidentServiceSeams}, BlockedVaultDeletion, BlockedVaultImport, DrawerMapping, ReconcileReport, ResidentConflict, VaultBridge};
use super::resident_support::{gate_note, seeded_gate, ResidentFixture, GATE_PATH, NOW};

const SIBLING_PATH: &str = "gate/conflicts/sibling-gate-note.md";
fn sibling_note(id: Uuid, body: &str) -> String {
    format!("---\nmoot_id: {id}\nwing: gate\nroom: conflicts\n---\n# Sibling gate note\n{body}")
}

fn seed_sibling(f: &ResidentFixture, vault: &MemoryVault) -> Uuid {
    let sibling = f.capture("# Sibling gate note\nSibling gate body.", None, AdjectiveExportability::Public, NOW - 1_500);
    vault.put(SIBLING_PATH, &sibling_note(sibling.lineage_id, "Sibling gate body."));
    f.service.export_estate_now();
    sibling.lineage_id
}

#[test]
fn resident_clock_stamps_export_receipt() {
    let vault = MemoryVault::new();
    let f = ResidentFixture::new(&vault);
    f.service.start().unwrap();
    f.service.stop();
    let entries = f.coordinator.lock().unwrap().diary_entries(&f.handle, VaultBridge::RECEIPT_AGENT_NAME, 100).unwrap();
    let exports: Vec<_> = entries.iter().filter_map(|entry| {
        let payload: serde_json::Value = serde_json::from_str(&entry.entry).unwrap();
        (payload["operation"] == "vault-export").then(|| (entry.filed_at, payload["occurredAt"].clone()))
    }).collect();
    assert_eq!(exports, vec![(NOW, serde_json::json!("2023-11-14T22:13:20.000Z"))]);
}

#[test]
fn vault_deletion_blocked() {
    let vault = MemoryVault::new();
    vault.put("ToDelete.md", "# Delete me\nThis note is deleted from the vault, never from the estate.");
    let f = ResidentFixture::new(&vault);
    f.service.start().unwrap();
    vault.remove("ToDelete.md");
    assert_eq!(f.service.check_vault_now(), ReconcileReport { vault_deletions_blocked: 1, ..Default::default() });
    f.service.stop();
    assert_eq!(f.service.blocked_deletions(), vec![BlockedVaultDeletion::new("ToDelete.md".into(), NOW)]);
    assert_eq!(f.believed(DrawerMapping::lineage_id("ToDelete")), vec!["# Delete me\nThis note is deleted from the vault, never from the estate."]);
}

#[test]
fn resident_clock_stamps_blocked_deletion() {
    let vault = MemoryVault::new();
    vault.put("delete.md", "# Delete\nKeep the estate copy.");
    let fixture = ResidentFixture::new(&vault);
    fixture.service.start().unwrap();
    vault.remove("delete.md");
    fixture.service.check_vault_now();
    assert_eq!(fixture.service.blocked_deletions(), vec![BlockedVaultDeletion::new("delete.md".into(), 1_700_000_000_000)]);
    fixture.service.stop();
}

#[test]
fn blocked_import_unmarking_imports_and_resumes_export() {
    let vault = MemoryVault::new();
    let f = ResidentFixture::new(&vault);
    let id = seeded_gate(&f, &vault);
    vault.put(GATE_PATH, &gate_note(id, "exportability: private\n", "Vault rejected body."));
    f.service.export_estate_now();
    vault.put(GATE_PATH, &gate_note(id, "", "Vault unmarked body."));
    f.service.export_estate_now();
    assert_eq!(f.believed(id), vec!["# Conflict gate note\nVault unmarked body."]);
    f.capture("# Conflict gate note\nEstate edit text.", Some(id), AdjectiveExportability::Public, NOW - 1_000);
    f.service.export_estate_now();
    f.service.stop();
    assert!(vault.read(GATE_PATH).is_some_and(|text| text.contains("Estate edit text.")));
    assert_eq!(f.service.blocked_imports(), vec![BlockedVaultImport::new(GATE_PATH.into(), NOW)]);
}

#[test]
fn blocked_import_holds_only_its_own_path() {
    let vault = MemoryVault::new();
    let f = ResidentFixture::new(&vault);
    let id = seeded_gate(&f, &vault);
    let sibling = seed_sibling(&f, &vault);
    let rejected = gate_note(id, "exportability: private\n", "Vault rejected body.");
    vault.put(GATE_PATH, &rejected);
    f.capture("# Sibling gate note\nEstate edit text.", Some(sibling), AdjectiveExportability::Public, NOW - 1_000);
    f.service.export_estate_now();
    f.service.stop();
    assert!(vault.read(SIBLING_PATH).is_some_and(|text| text.contains("Estate edit text.")));
    assert_eq!(vault.read(GATE_PATH), Some(rejected));
    assert_eq!(f.service.blocked_imports(), vec![BlockedVaultImport::new(GATE_PATH.into(), NOW)]);
}

#[test]
fn blocked_import_outside_partial_screen_keeps_hold() {
    let vault = MemoryVault::new();
    let f = ResidentFixture::new(&vault);
    let id = seeded_gate(&f, &vault);
    let sibling = seed_sibling(&f, &vault);
    let rejected = gate_note(id, "exportability: private\n", "Vault rejected body.");
    vault.put(GATE_PATH, &rejected);
    f.service.export_estate_now();
    vault.put(SIBLING_PATH, &sibling_note(sibling, "Vault edit text."));
    assert_eq!(f.service.check_vault_now(), ReconcileReport { sync_count: 1, ..Default::default() });
    assert_eq!(f.believed(sibling), vec!["# Sibling gate note\nVault edit text."]);
    f.service.export_estate_now();
    f.service.stop();
    assert_eq!(vault.read(GATE_PATH), Some(rejected));
    assert_eq!(f.service.blocked_imports(), vec![BlockedVaultImport::new(GATE_PATH.into(), NOW)]);
    assert_eq!(f.service.pending_conflicts(), vec![]);
}

#[test]
fn blocked_import_excluded_from_export_report_and_receipt() {
    let vault = MemoryVault::new();
    let f = ResidentFixture::new(&vault);
    let id = seeded_gate(&f, &vault);
    seed_sibling(&f, &vault);
    let rejected = gate_note(id, "exportability: private\n", "Vault rejected body.");
    vault.put(GATE_PATH, &rejected);
    f.service.export_estate_now();
    let previous: HashSet<_> = f.coordinator.lock().unwrap().diary_entries(&f.handle, VaultBridge::RECEIPT_AGENT_NAME, 100).unwrap().into_iter().map(|entry| entry.id).collect();
    let report = f.service.export_estate_now();
    let after = f.coordinator.lock().unwrap().diary_entries(&f.handle, VaultBridge::RECEIPT_AGENT_NAME, 100).unwrap();
    f.service.stop();
    assert_eq!(report, ReconcileReport { sync_count: 1, ..Default::default() });
    let payloads: Vec<serde_json::Value> = after.iter().filter(|entry| !previous.contains(&entry.id)).map(|entry| serde_json::from_str(&entry.entry).unwrap()).filter(|payload: &serde_json::Value| payload["operation"] == "vault-export").collect();
    assert_eq!(payloads.iter().map(|value| (value["notesExported"].clone(), value["scope"].clone(), value["destination"].clone())).collect::<Vec<_>>(), vec![(serde_json::json!(1), serde_json::json!("exportable"), serde_json::json!(vault.vault_path().display().to_string()))]);
    assert_eq!(vault.read(GATE_PATH), Some(rejected));
    assert_eq!(f.service.blocked_imports(), vec![BlockedVaultImport::new(GATE_PATH.into(), NOW)]);
}

#[test]
fn blocked_import_survives_sibling_conflict_write_back() {
    let vault = MemoryVault::new();
    let f = ResidentFixture::new(&vault);
    let id = seeded_gate(&f, &vault);
    let sibling = seed_sibling(&f, &vault);
    let rejected = gate_note(id, "exportability: private\n", "Vault rejected body.");
    vault.put(GATE_PATH, &rejected);
    f.service.export_estate_now();
    f.capture("# Sibling gate note\nEstate edit text.", Some(sibling), AdjectiveExportability::Public, NOW - 1_000);
    vault.put(SIBLING_PATH, &sibling_note(sibling, "Vault edit text."));
    assert_eq!(f.service.check_vault_now(), ReconcileReport { conflicts_resolved: 1, ..Default::default() });
    f.service.stop();
    assert_eq!(f.service.pending_conflicts(), vec![ResidentConflict::new(sibling, SIBLING_PATH.into(), "# Sibling gate note\nEstate edit text.".into(), NOW)]);
    assert_eq!(vault.read(GATE_PATH), Some(rejected));
    assert!(vault.read(SIBLING_PATH).is_some_and(|text| text.contains("Estate edit text.") && !text.contains("Vault edit text.")));
}
