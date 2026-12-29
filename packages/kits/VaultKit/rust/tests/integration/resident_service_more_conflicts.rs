use locus_kit::adjectives::AdjectiveExportability;
use uuid::Uuid;
use vault_kit::{test_seams::{MemoryVault, ResidentServiceSeams}, DrawerMapping, ReconcileReport, ResidentConflict};
use super::resident_support::{gate_note, seeded_gate, ResidentFixture, GATE_PATH, NOW, ORIGINAL};

const EDITED: &str = "# Conflict gate note\nVault edit text.";
const ESTATE: &str = "# Conflict gate note\nEstate edit text.";
const COPY: &str = "gate/conflicts/human-copy.md";
const RENAMED: &str = "gate/conflicts/human-renamed.md";

#[test]
fn conflict_control_vault_copy_then_edit_either() {
    let vault = MemoryVault::new();
    let f = ResidentFixture::new(&vault);
    let id = seeded_gate(&f, &vault);
    vault.put(COPY, &gate_note(id, "", "Estate original body."));
    assert_eq!(f.service.check_vault_now(), ReconcileReport::default());
    vault.put(GATE_PATH, &gate_note(id, "", "Original file edit."));
    assert_eq!(f.service.check_vault_now(), ReconcileReport { sync_count: 1, ..Default::default() });
    assert_eq!(f.believed(id), vec!["# Conflict gate note\nOriginal file edit."]);
    assert_eq!(f.service.export_estate_now(), ReconcileReport::default());
    vault.put(COPY, &gate_note(id, "", "Vault edit text."));
    assert_eq!(f.service.check_vault_now(), ReconcileReport { sync_count: 1, ..Default::default() });
    f.service.stop();
    assert_eq!(f.believed(DrawerMapping::lineage_id("gate/conflicts/human-copy")), vec![EDITED]);
    assert_eq!(f.believed(id), vec!["# Conflict gate note\nOriginal file edit."]);
    assert_eq!(f.service.pending_conflicts(), vec![]);
}

#[test]
fn conflict_control_vault_rename_then_edit() {
    let vault = MemoryVault::new();
    let f = ResidentFixture::new(&vault);
    let id = seeded_gate(&f, &vault);
    vault.remove(GATE_PATH);
    vault.put(RENAMED, &gate_note(id, "", "Estate original body."));
    let renamed = f.service.check_vault_now();
    assert_eq!(renamed, ReconcileReport { vault_deletions_blocked: 1, ..Default::default() });
    assert_eq!(f.service.export_estate_now(), ReconcileReport { sync_count: 1, ..Default::default() });
    vault.put(RENAMED, &gate_note(id, "", "Vault edit text."));
    assert_eq!(f.service.check_vault_now(), ReconcileReport { sync_count: 1, ..Default::default() });
    f.service.stop();
    assert_eq!(f.believed(DrawerMapping::lineage_id("gate/conflicts/human-renamed")), vec![EDITED]);
    assert_eq!(f.believed(id), vec![ORIGINAL]);
    assert_eq!(f.service.pending_conflicts(), vec![]);
}

#[test]
fn conflict_gate_non_exportable_lineage() {
    let vault = MemoryVault::new();
    let f = ResidentFixture::new(&vault);
    let id = seeded_gate(&f, &vault);
    vault.put(GATE_PATH, &gate_note(id, "", "First vault edit."));
    assert_eq!(f.service.check_vault_now(), ReconcileReport { sync_count: 1, ..Default::default() });
    f.capture(ESTATE, Some(id), AdjectiveExportability::Private, NOW - 1_000);
    let contested = gate_note(id, "", "Vault edit text.");
    vault.put(GATE_PATH, &contested);
    assert_eq!(f.service.check_vault_now(), ReconcileReport { conflicts_resolved: 1, ..Default::default() });
    assert_eq!(vault.read(GATE_PATH), Some(contested));
    let first = vec![ResidentConflict::new(id, GATE_PATH.into(), ESTATE.into(), NOW)];
    assert_eq!(f.service.pending_conflicts(), first);
    vault.put(GATE_PATH, &gate_note(id, "", "Third vault edit."));
    assert_eq!(f.service.check_vault_now(), ReconcileReport { sync_count: 1, ..Default::default() });
    f.service.stop();
    assert_eq!(f.believed(id), vec!["# Conflict gate note\nThird vault edit."]);
    assert_eq!(f.service.pending_conflicts(), first);
}

#[test]
fn conflict_gate_repeated_events() {
    let vault = MemoryVault::new();
    let f = ResidentFixture::new(&vault);
    let id = seeded_gate(&f, &vault);
    vault.put(GATE_PATH, &gate_note(id, "", "Vault edit text."));
    f.capture(ESTATE, Some(id), AdjectiveExportability::Public, NOW - 1_000);
    assert_eq!(f.service.export_estate_now(), ReconcileReport { sync_count: 1, conflicts_resolved: 1, vault_deletions_blocked: 0 });
    vault.put(GATE_PATH, &gate_note(id, "", "Second vault edit."));
    f.capture("# Conflict gate note\nSecond estate edit.", Some(id), AdjectiveExportability::Public, NOW);
    assert_eq!(f.service.check_vault_now(), ReconcileReport { conflicts_resolved: 1, ..Default::default() });
    f.service.stop();
    assert_eq!(f.service.pending_conflicts(), vec![
        ResidentConflict::new(id, GATE_PATH.into(), ESTATE.into(), NOW),
        ResidentConflict::new(id, GATE_PATH.into(), "# Conflict gate note\nSecond estate edit.".into(), NOW),
    ]);
    assert_eq!(f.believed(id), vec!["# Conflict gate note\nSecond estate edit."]);
}

#[test]
fn restart_control_later_failure_retry_imports_without_classification() {
    let vault = MemoryVault::new();
    let f = ResidentFixture::new(&vault);
    seeded_gate(&f, &vault);
    let later = Uuid::new_v4();
    vault.put(GATE_PATH, &gate_note(later, "", "Later lineage first body."));
    vault.put("later.md", "Later vault note.");
    vault.set_unreadable("later.md", true);
    assert_eq!(f.service.check_vault_now(), ReconcileReport::default());
    f.capture("# Conflict gate note\nLater lineage first body.", Some(later), AdjectiveExportability::Public, NOW - 1_000);
    f.capture("# Conflict gate note\nLater lineage second body.", Some(later), AdjectiveExportability::Public, NOW);
    vault.set_unreadable("later.md", false);
    assert_eq!(f.service.check_vault_now(), ReconcileReport::default());
    f.service.export_estate_now();
    f.service.stop();
    assert_eq!(f.believed(later), vec!["# Conflict gate note\nLater lineage first body."]);
}

#[test]
fn conflict_gate_estate_rename() {
    let vault = MemoryVault::new();
    let f = ResidentFixture::new(&vault);
    let id = seeded_gate(&f, &vault);
    vault.put(GATE_PATH, &gate_note(id, "", "Vault edit text."));
    let estate = "# Renamed conflict gate note\nEstate edit text.";
    f.capture(estate, Some(id), AdjectiveExportability::Public, NOW - 1_000);
    assert_eq!(f.service.export_estate_now(), ReconcileReport { sync_count: 1, conflicts_resolved: 1, vault_deletions_blocked: 0 });
    let renamed_path = "gate/conflicts/renamed-conflict-gate-note.md";
    assert!(vault.read(renamed_path).is_some_and(|text| text.contains("Estate edit text.")));
    vault.put(GATE_PATH, &gate_note(id, "", "Stale old-file edit."));
    assert_eq!(f.service.check_vault_now(), ReconcileReport { conflicts_resolved: 1, ..Default::default() });
    f.service.stop();
    assert_eq!(f.service.pending_conflicts(), vec![
        ResidentConflict::new(id, GATE_PATH.into(), estate.into(), NOW),
        ResidentConflict::new(id, GATE_PATH.into(), estate.into(), NOW),
    ]);
    assert_eq!(f.believed(id), vec![estate]);
    assert!(vault.read(GATE_PATH).is_some_and(|text| text.contains("Stale old-file edit.")));
}
