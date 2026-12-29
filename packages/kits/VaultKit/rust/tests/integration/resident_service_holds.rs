use locus_kit::adjectives::AdjectiveExportability;
use vault_kit::{test_seams::{MemoryVault, ResidentServiceSeams}, BlockedVaultDeletion, BlockedVaultImport, ReconcileReport, ResidentConflict};

use super::resident_support::{gate_note, seeded_gate, ResidentFixture, GATE_PATH, NOW, ORIGINAL};

#[test]
fn blocked_import_survives_estate_poll() {
    let vault = MemoryVault::new();
    let fixture = ResidentFixture::new(&vault);
    let lineage = seeded_gate(&fixture, &vault);
    let rejected = gate_note(lineage, "exportability: private\n", "Vault rejected body.");
    vault.put(GATE_PATH, &rejected);
    fixture.service.export_estate_now();
    fixture.service.stop();
    assert_eq!(fixture.service.blocked_imports(), vec![BlockedVaultImport::new(GATE_PATH.into(), NOW)]);
    assert_eq!(vault.read(GATE_PATH), Some(rejected));
    assert_eq!(fixture.lineage_contents(lineage), vec![ORIGINAL]);
}

#[test]
fn blocked_import_recorded_once_per_standing_rejection() {
    let vault = MemoryVault::new();
    let fixture = ResidentFixture::new(&vault);
    let lineage = seeded_gate(&fixture, &vault);
    let rejected = gate_note(lineage, "exportability: private\n", "Vault rejected body.");
    vault.put(GATE_PATH, &rejected);
    fixture.service.export_estate_now();
    fixture.service.export_estate_now();
    fixture.service.check_vault_now();
    vault.put(GATE_PATH, &rejected);
    fixture.service.check_vault_now();
    let first = fixture.service.blocked_imports();
    let further = gate_note(lineage, "exportability: private\n", "Vault further rejected body.");
    vault.put(GATE_PATH, &further);
    fixture.service.check_vault_now();
    fixture.service.export_estate_now();
    fixture.service.stop();
    assert_eq!(first, vec![BlockedVaultImport::new(GATE_PATH.into(), NOW)]);
    assert_eq!(fixture.service.blocked_imports(), vec![BlockedVaultImport::new(GATE_PATH.into(), NOW), BlockedVaultImport::new(GATE_PATH.into(), NOW)]);
    assert_eq!(vault.read(GATE_PATH), Some(further));
}

#[test]
fn blocked_import_holds_across_restart() {
    let vault = MemoryVault::new();
    let fixture = ResidentFixture::new(&vault);
    let lineage = seeded_gate(&fixture, &vault);
    fixture.service.stop();
    let rejected = gate_note(lineage, "exportability: private\n", "Vault rejected body.");
    vault.put(GATE_PATH, &rejected);
    fixture.service.start().unwrap();
    fixture.service.stop();
    fixture.service.start().unwrap();
    fixture.service.stop();
    assert_eq!(fixture.service.blocked_imports(), vec![BlockedVaultImport::new(GATE_PATH.into(), NOW)]);
    assert_eq!(vault.read(GATE_PATH), Some(rejected));
}

#[test]
fn blocked_import_holds_for_every_rejection_reason() {
    for label in ["exportability: private\n", "sensitivity: secret\n", "Sensitivity: normal\n", "exportability: PUBLIC\n"] {
        let vault = MemoryVault::new();
        let fixture = ResidentFixture::new(&vault);
        let lineage = seeded_gate(&fixture, &vault);
        let rejected = gate_note(lineage, label, "Vault rejected body.");
        vault.put(GATE_PATH, &rejected);
        fixture.service.export_estate_now();
        fixture.service.stop();
        assert_eq!(fixture.service.blocked_imports(), vec![BlockedVaultImport::new(GATE_PATH.into(), NOW)], "{label}");
        assert_eq!(vault.read(GATE_PATH), Some(rejected));
    }
}

#[test]
fn blocked_import_record_carries_path_and_detection_time() {
    let vault = MemoryVault::new();
    let fixture = ResidentFixture::new(&vault);
    let lineage = seeded_gate(&fixture, &vault);
    vault.put(GATE_PATH, &gate_note(lineage, "exportability: private\n", "Vault rejected body."));
    fixture.service.check_vault_now();
    fixture.service.stop();
    assert_eq!(fixture.service.blocked_imports(), vec![BlockedVaultImport::new(GATE_PATH.into(), NOW)]);
}

#[test]
fn blocked_import_ends_when_note_leaves_path() {
    let vault = MemoryVault::new();
    let fixture = ResidentFixture::new(&vault);
    let lineage = seeded_gate(&fixture, &vault);
    vault.put(GATE_PATH, &gate_note(lineage, "exportability: private\n", "Vault rejected body."));
    fixture.service.export_estate_now();
    vault.remove(GATE_PATH);
    fixture.service.check_vault_now();
    fixture.service.export_estate_now();
    fixture.service.stop();
    assert_eq!(fixture.service.blocked_imports(), vec![BlockedVaultImport::new(GATE_PATH.into(), NOW)]);
    assert_eq!(fixture.service.blocked_deletions(), vec![BlockedVaultDeletion::new(GATE_PATH.into(), NOW)]);
    assert!(vault.read(GATE_PATH).is_some_and(|text| text.contains(ORIGINAL)));
}

#[test]
fn blocked_import_withheld_export_keeps_conflict_baseline() {
    let vault = MemoryVault::new();
    let fixture = ResidentFixture::new(&vault);
    let lineage = seeded_gate(&fixture, &vault);
    let rejected = gate_note(lineage, "exportability: private\n", "Vault rejected body.");
    vault.put(GATE_PATH, &rejected);
    fixture.service.export_estate_now();
    fixture.capture("# Conflict gate note\nEstate edit text.", Some(lineage), AdjectiveExportability::Public, NOW - 1_000);
    fixture.service.export_estate_now();
    let while_held = vault.read(GATE_PATH);
    vault.put(GATE_PATH, &gate_note(lineage, "", "Vault unmarked body."));
    let report = fixture.service.check_vault_now();
    fixture.service.stop();
    assert_eq!(report, ReconcileReport { conflicts_resolved: 1, ..Default::default() });
    assert_eq!(while_held, Some(rejected));
    assert_eq!(fixture.service.pending_conflicts(), vec![ResidentConflict::new(lineage, GATE_PATH.into(), "# Conflict gate note\nEstate edit text.".into(), NOW)]);
    assert!(vault.read(GATE_PATH).is_some_and(|text| text.contains("Estate edit text.")));
}
