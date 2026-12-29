use locus_kit::adjectives::AdjectiveExportability;
use vault_kit::{test_seams::{MemoryVault, ResidentServiceSeams}, ReconcileReport, ResidentConflict};
use super::resident_support::{gate_note, seeded_gate, ResidentFixture, GATE_PATH, NOW};

const ESTATE_EDIT: &str = "# Conflict gate note\nEstate edit text.";

#[test]
fn partial_write_refreshes_baseline_for_written_note() {
    let vault = MemoryVault::new();
    let f = ResidentFixture::new(&vault);
    let lineage = seeded_gate(&f, &vault);
    f.capture(ESTATE_EDIT, Some(lineage), AdjectiveExportability::Public, NOW - 1_000);
    vault.set_write_fails("gate/conflicts/index.md", true);
    assert_eq!(f.service.export_estate_now(), ReconcileReport::default());
    assert!(vault.read(GATE_PATH).is_some_and(|text| text.contains("Estate edit text.")));
    vault.set_write_fails("gate/conflicts/index.md", false);
    vault.put(GATE_PATH, &gate_note(lineage, "", "Vault edit text."));
    assert_eq!(f.service.check_vault_now(), ReconcileReport { sync_count: 1, ..Default::default() });
    f.service.stop();
    assert_eq!(f.believed(lineage), vec!["# Conflict gate note\nVault edit text."]);
    assert_eq!(f.service.pending_conflicts(), vec![]);
}

#[test]
fn partial_write_keeps_baseline_for_unwritten_note() {
    let vault = MemoryVault::new();
    let f = ResidentFixture::new(&vault);
    let lineage = seeded_gate(&f, &vault);
    f.capture(ESTATE_EDIT, Some(lineage), AdjectiveExportability::Public, NOW - 1_000);
    vault.set_write_fails(GATE_PATH, true);
    assert_eq!(f.service.export_estate_now(), ReconcileReport::default());
    assert!(vault.read(GATE_PATH).is_some_and(|text| text.contains("Estate original body.")));
    vault.set_write_fails(GATE_PATH, false);
    vault.put(GATE_PATH, &gate_note(lineage, "", "Vault edit text."));
    assert_eq!(f.service.check_vault_now(), ReconcileReport { conflicts_resolved: 1, ..Default::default() });
    f.service.stop();
    assert_eq!(f.service.pending_conflicts(), vec![ResidentConflict::new(lineage, GATE_PATH.into(), ESTATE_EDIT.into(), NOW)]);
    assert_eq!(f.believed(lineage), vec![ESTATE_EDIT]);
    assert!(vault.read(GATE_PATH).is_some_and(|text| text.contains("Estate edit text.") && !text.contains("Vault edit text.")));
}
