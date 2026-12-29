use locus_kit::adjectives::AdjectiveExportability;
use vault_kit::{BlockedVaultImport, BlockedVaultImportReason, ResidentConflict, VaultExportManifest,
    test_seams::{MemoryVault, ResidentServiceSeams}};
use super::resident_support::{gate_note, seeded_gate, ResidentFixture, GATE_PATH, NOW, ORIGINAL};

const ESTATE: &str = "# Conflict gate note\nEstate edit text.";
const VAULT: &str = "# Conflict gate note\nVault edit text.";

fn manifest(vault: &MemoryVault) -> VaultExportManifest {
    VaultExportManifest::decode(&vault.manifest_bytes().unwrap()).unwrap()
}

#[test]
fn restart_records_conflict_when_both_changed_with_stamp() {
    let vault = MemoryVault::new();
    let fixture = ResidentFixture::new(&vault);
    let lineage = seeded_gate(&fixture, &vault);
    fixture.service.stop();
    fixture.capture(ESTATE, Some(lineage), AdjectiveExportability::Public, NOW - 1_000);
    vault.put(GATE_PATH, &gate_note(lineage, "", "Vault edit text."));
    fixture.service.start().unwrap();
    fixture.service.stop();
    assert_eq!(fixture.believed(lineage), vec![ESTATE]);
    assert_eq!(fixture.service.pending_conflicts(), vec![ResidentConflict::new(lineage, GATE_PATH.into(), ESTATE.into(), NOW)]);
    let text = vault.read(GATE_PATH).unwrap();
    assert!(text.contains("Estate edit text."));
    assert!(!text.contains("Vault edit text."));
}

#[test]
fn stampless_import_does_not_hold_next_export() {
    let vault = MemoryVault::new();
    let fixture = ResidentFixture::new(&vault);
    let lineage = seeded_gate(&fixture, &vault);
    fixture.service.stop();
    vault.set_manifest_bytes(None);
    vault.put(GATE_PATH, &gate_note(lineage, "", "Vault edit text."));
    fixture.service.start().unwrap();
    assert_eq!(fixture.believed(lineage), vec![VAULT]);
    assert_eq!(fixture.service.blocked_imports(), vec![BlockedVaultImport::with_reason(GATE_PATH.into(), NOW, BlockedVaultImportReason::ImportedWithoutStamp)]);
    assert_eq!(fixture.service.pending_conflicts(), vec![]);
    fixture.capture(ESTATE, Some(lineage), AdjectiveExportability::Public, NOW + 1_000);
    fixture.service.export_estate_now();
    assert!(vault.read(GATE_PATH).unwrap().contains("Estate edit text."));
    assert_eq!(fixture.service.blocked_imports(), vec![BlockedVaultImport::with_reason(GATE_PATH.into(), NOW, BlockedVaultImportReason::ImportedWithoutStamp)]);
    fixture.service.stop();
}

#[test]
fn fenced_double_change_recorded_once_across_restarts() {
    let vault = MemoryVault::new();
    let fixture = ResidentFixture::new(&vault);
    let lineage = seeded_gate(&fixture, &vault);
    fixture.service.stop();
    vault.put(GATE_PATH, &gate_note(lineage, "", "Vault edit text."));
    fixture.capture(ESTATE, Some(lineage), AdjectiveExportability::Private, NOW - 1_000);
    fixture.service.start().unwrap();
    let expected = vec![ResidentConflict::new(lineage, GATE_PATH.into(), ESTATE.into(), NOW)];
    assert_eq!(fixture.service.pending_conflicts(), expected);
    assert_eq!(fixture.believed(lineage), vec![ESTATE]);
    assert!(vault.read(GATE_PATH).unwrap().contains("Vault edit text."));
    fixture.service.stop();
    fixture.service.start().unwrap();
    assert_eq!(fixture.service.pending_conflicts(), expected);
    assert!(vault.read(GATE_PATH).unwrap().contains("Vault edit text."));
    fixture.service.stop();
}

#[test]
fn renderer_change_alone_is_unchanged() {
    let vault = MemoryVault::new();
    let fixture = ResidentFixture::new(&vault);
    let lineage = seeded_gate(&fixture, &vault);
    let rows = fixture.coordinator.lock().unwrap().drawers_carrying_lineages(&fixture.handle, &[lineage]).unwrap();
    let row = rows.iter().find(|row| row.is_currently_believed()).unwrap();
    fixture.service.stop();
    let rendered = vault.read(GATE_PATH).unwrap();
    let variant = rendered.replacen("---\n", "---\n\n", 1);
    assert_ne!(variant, rendered);
    vault.put(GATE_PATH, &variant);
    let mut input = manifest(&vault);
    input.files.get_mut(GATE_PATH).unwrap().sha256 = vault_kit::VaultExportManifestEntry::sha256_hex(&variant);
    vault.set_manifest_bytes(Some(&input.encoded()));
    fixture.service.start().unwrap();
    let after = fixture.coordinator.lock().unwrap().drawers_carrying_lineages(&fixture.handle, &[lineage]).unwrap();
    assert_eq!(after.iter().filter(|row| row.is_currently_believed()).map(|row| &row.id).collect::<Vec<_>>(), vec![&row.id]);
    assert_eq!(fixture.service.pending_conflicts(), vec![]);
    assert_eq!(fixture.service.blocked_imports(), vec![]);
    fixture.service.stop();
}

#[test]
fn memory_manifest_round_trip_and_hidden_from_notes() {
    let vault = MemoryVault::new();
    vault.set_manifest_bytes(Some(br#"{"version":2,"exportedAt":"old","noteCount":1,"files":{"a.md":{"sha256":"hash","drawerID":"row"}}}"#));
    let fixture = ResidentFixture::new(&vault);
    seeded_gate(&fixture, &vault);
    let output = manifest(&vault);
    assert_eq!(output.files.get("a.md"), Some(&vault_kit::VaultExportManifestEntry::new("hash".into(), Some("row".into()))));
    assert_eq!(output.exported_at, "2023-11-14T22:13:20Z");
    assert!(fixture.contents(".moot/export-manifest").is_empty());
    fixture.service.stop();
}

/// A lineage fixed by the test, so the imported note's bytes and hash are known.
const FIXED_LINEAGE: &str = "5e1f0000-0000-4000-8000-00000000c0de";
/// SHA-256 of `gate_note(FIXED_LINEAGE, "", "Vault edit text.")`, the 118 bytes
/// "---\nmoot_id: 5e1f0000-0000-4000-8000-00000000c0de\nwing: gate\nroom: conflicts\n---\n# Conflict gate note\nVault edit text.",
/// computed with `shasum -a 256`.
const VAULT_EDIT_SHA256: &str = "790067b8b3d364bc58e8097b087c4bc9d8e4d6f723e6b0657d2c82b52ebb50b6";

#[test]
fn stamps_advance_after_export_and_import() {
    let vault = MemoryVault::new();
    let fixture = ResidentFixture::new(&vault);
    let lineage = uuid::Uuid::parse_str(FIXED_LINEAGE).unwrap();
    fixture.capture(ORIGINAL, Some(lineage), AdjectiveExportability::Public, NOW - 2_000);
    vault.put(GATE_PATH, &gate_note(lineage, "", "Estate original body."));
    fixture.service.start().unwrap();
    let initial = manifest(&vault).files[GATE_PATH].clone();
    let initial_rows = fixture.coordinator.lock().unwrap().drawers_carrying_lineages(&fixture.handle, &[lineage]).unwrap();
    let initial_row = initial_rows.iter().find(|row| row.is_currently_believed()).unwrap();
    assert_eq!(initial.drawer_id.as_deref(), Some(initial_row.id.as_str()));
    vault.put(GATE_PATH, &gate_note(lineage, "", "Vault edit text."));
    fixture.service.check_vault_now();
    assert_eq!(fixture.believed(lineage), vec![VAULT]);
    let rows = fixture.coordinator.lock().unwrap().drawers_carrying_lineages(&fixture.handle, &[lineage]).unwrap();
    let imported = rows.iter().find(|row| row.is_currently_believed()).unwrap();
    assert_ne!(imported.id, initial_row.id);
    let stamp = manifest(&vault).files[GATE_PATH].clone();
    assert_eq!(stamp.drawer_id.as_deref(), Some(imported.id.as_str()));
    assert_eq!(stamp.sha256, VAULT_EDIT_SHA256);
    fixture.service.stop();
}

#[test]
fn failed_export_does_not_advance_stamp() {
    let vault = MemoryVault::new();
    let fixture = ResidentFixture::new(&vault);
    let lineage = seeded_gate(&fixture, &vault);
    let before = manifest(&vault).files[GATE_PATH].clone();
    vault.set_write_fails(GATE_PATH, true);
    fixture.capture(ESTATE, Some(lineage), AdjectiveExportability::Public, NOW - 1_000);
    fixture.service.export_estate_now();
    let after = manifest(&vault).files[GATE_PATH].clone();
    assert_eq!(after.sha256, before.sha256);
    assert_eq!(after.drawer_id, None);
    fixture.service.stop();
}

#[test]
fn stamped_vault_only_edit_imports() {
    let vault = MemoryVault::new();
    let fixture = ResidentFixture::new(&vault);
    let lineage = seeded_gate(&fixture, &vault);
    fixture.service.stop();
    vault.put(GATE_PATH, &gate_note(lineage, "", "Vault edit text."));
    fixture.service.start().unwrap();
    assert_eq!(fixture.believed(lineage), vec![VAULT]);
    assert_eq!(fixture.service.pending_conflicts(), vec![]);
    assert_eq!(fixture.service.blocked_imports(), vec![]);
    fixture.service.stop();
}

#[test]
fn stamped_estate_only_edit_exports() {
    let vault = MemoryVault::new();
    let fixture = ResidentFixture::new(&vault);
    let lineage = seeded_gate(&fixture, &vault);
    fixture.service.stop();
    fixture.capture(ESTATE, Some(lineage), AdjectiveExportability::Public, NOW - 1_000);
    fixture.service.start().unwrap();
    assert_eq!(fixture.believed(lineage), vec![ESTATE]);
    assert!(vault.read(GATE_PATH).unwrap().contains("Estate edit text."));
    assert_eq!(fixture.service.pending_conflicts(), vec![]);
    assert_eq!(fixture.service.blocked_imports(), vec![]);
    fixture.service.stop();
}

fn assert_unusable_stamp(vault: &MemoryVault, fixture: &ResidentFixture, lineage: uuid::Uuid) {
    vault.put(GATE_PATH, &gate_note(lineage, "", "Vault edit text."));
    fixture.capture(ESTATE, Some(lineage), AdjectiveExportability::Public, NOW - 1_000);
    fixture.service.start().unwrap();
    assert_eq!(fixture.believed(lineage), vec![VAULT]);
    assert_eq!(fixture.service.blocked_imports(), vec![BlockedVaultImport::with_reason(GATE_PATH.into(), NOW, BlockedVaultImportReason::ImportedWithoutStamp)]);
    assert_eq!(fixture.service.pending_conflicts(), vec![]);
    fixture.service.stop();
}

#[test]
fn future_manifest_version_is_stampless() {
    let vault = MemoryVault::new();
    let fixture = ResidentFixture::new(&vault);
    let lineage = seeded_gate(&fixture, &vault);
    fixture.service.stop();
    let mut input = manifest(&vault);
    input.version = Some(3);
    vault.set_manifest_bytes(Some(&input.encoded()));
    assert_unusable_stamp(&vault, &fixture, lineage);
}

#[test]
fn precleared_stamp_is_stampless_after_crash() {
    let vault = MemoryVault::new();
    let fixture = ResidentFixture::new(&vault);
    let lineage = seeded_gate(&fixture, &vault);
    fixture.service.stop();
    let mut input = manifest(&vault);
    input.files.get_mut(GATE_PATH).unwrap().drawer_id = None;
    vault.set_manifest_bytes(Some(&input.encoded()));
    assert_unusable_stamp(&vault, &fixture, lineage);
}

#[test]
fn service_screen_rejection_has_screen_rejected_reason() {
    let vault = MemoryVault::new();
    let fixture = ResidentFixture::new(&vault);
    seeded_gate(&fixture, &vault);
    vault.put("protected.md", "---\nexportability: private\n---\n# Protected\nPrivate body.");
    fixture.service.check_vault_now();
    assert_eq!(fixture.service.blocked_imports(), vec![BlockedVaultImport::new("protected.md".into(), NOW)]);
    assert_eq!(fixture.service.blocked_imports()[0].reason, BlockedVaultImportReason::ScreenRejected);
    assert_eq!(fixture.contents("protected"), Vec::<String>::new());
    fixture.service.stop();
}

#[test]
fn service_manifest_uses_clock_whole_seconds() {
    let vault = MemoryVault::new();
    let fixture = ResidentFixture::new(&vault);
    seeded_gate(&fixture, &vault);
    assert_eq!(manifest(&vault).exported_at, "2023-11-14T22:13:20Z");
    fixture.service.stop();
}

#[test]
fn projection_precedes_adapter_and_names_actual_row() {
    let vault = MemoryVault::new();
    let fixture = ResidentFixture::new(&vault);
    let row = fixture.capture("# Conflict gate note\nEstate original body.", None, AdjectiveExportability::Public, NOW - 2_000);
    fixture.service.start().unwrap();
    let text = vault.read(GATE_PATH).unwrap();
    assert!(text.contains("Estate original body."));
    let output = VaultExportManifest::decode(&vault.manifest_bytes().unwrap()).unwrap();
    assert_eq!(output.files.len(), 1);
    assert_eq!(output.files[GATE_PATH].drawer_id.as_deref(), Some(row.id.as_str()));
    fixture.service.stop();
}
