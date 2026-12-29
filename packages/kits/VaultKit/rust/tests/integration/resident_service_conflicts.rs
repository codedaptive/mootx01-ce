use locus_kit::adjectives::AdjectiveExportability;
use vault_kit::{test_seams::{MemoryVault, ResidentServiceSeams}, ReconcileReport, ResidentConflict};

use super::resident_support::{gate_note, seeded_gate, ResidentFixture, GATE_PATH, NOW, ORIGINAL};

const ESTATE: &str = "# Conflict gate note\nEstate edit text.";
const NEW_PATH: &str = "gate/conflicts/human-path.md";

fn assert_double_change(export_first: bool) {
    let vault = MemoryVault::new();
    let fixture = ResidentFixture::new(&vault);
    let lineage = seeded_gate(&fixture, &vault);
    vault.put(GATE_PATH, &gate_note(lineage, "", "Vault edit text."));
    fixture.capture(ESTATE, Some(lineage), AdjectiveExportability::Public, NOW - 1_000);
    let first = if export_first { fixture.service.export_estate_now() } else { fixture.service.check_vault_now() };
    let second = if export_first { fixture.service.check_vault_now() } else { fixture.service.export_estate_now() };
    fixture.service.stop();
    assert_eq!(first, ReconcileReport { sync_count: usize::from(export_first), conflicts_resolved: 1, vault_deletions_blocked: 0 });
    assert_eq!(second.conflicts_resolved, 0);
    assert_eq!(fixture.service.pending_conflicts(), vec![ResidentConflict::new(lineage, GATE_PATH.into(), ESTATE.into(), NOW)]);
    assert!(vault.read(GATE_PATH).is_some_and(|text| text.contains("Estate edit text.") && !text.contains("Vault edit text.")));
}

#[test]
fn conflict_gate_vault_tick_first() { assert_double_change(false); }

#[test]
fn conflict_gate_estate_poll_first() { assert_double_change(true); }

#[test]
fn resident_clock_stamps_conflict() { assert_double_change(false); }

#[test]
fn conflict_control_estate_only() {
    let vault = MemoryVault::new();
    let fixture = ResidentFixture::new(&vault);
    let lineage = seeded_gate(&fixture, &vault);
    fixture.capture(ESTATE, Some(lineage), AdjectiveExportability::Public, NOW - 1_000);
    let imported = fixture.service.check_vault_now();
    let exported = fixture.service.export_estate_now();
    fixture.service.stop();
    assert_eq!(imported, ReconcileReport::default());
    assert_eq!(exported, ReconcileReport { sync_count: 1, ..Default::default() });
    assert_eq!(fixture.service.pending_conflicts(), vec![]);
    assert!(vault.read(GATE_PATH).is_some_and(|text| text.contains("Estate edit text.")));
}

#[test]
fn conflict_control_vault_only() {
    let vault = MemoryVault::new();
    let fixture = ResidentFixture::new(&vault);
    let lineage = seeded_gate(&fixture, &vault);
    let edited = gate_note(lineage, "", "Vault edit text.");
    vault.put(GATE_PATH, &edited);
    fixture.service.export_estate_now();
    fixture.service.check_vault_now();
    fixture.service.stop();
    assert_eq!(fixture.believed(lineage), vec!["# Conflict gate note\nVault edit text."]);
    assert_eq!(vault.read(GATE_PATH), Some(edited));
    assert_eq!(fixture.service.pending_conflicts(), vec![]);
}

fn assert_path_change(copy: bool, edit: bool, estate_edit: bool) {
    let vault = MemoryVault::new();
    let fixture = ResidentFixture::new(&vault);
    let lineage = seeded_gate(&fixture, &vault);
    if !copy { vault.remove(GATE_PATH); }
    vault.put(NEW_PATH, &gate_note(lineage, "", if edit { "Vault edit text." } else { "Estate original body." }));
    if estate_edit {
        fixture.capture(ESTATE, Some(lineage), AdjectiveExportability::Public, NOW - 1_000);
    }
    let report = fixture.service.check_vault_now();
    let original_contents = fixture.lineage_contents(lineage);
    let path_contents = fixture.contents("gate/conflicts/human-path");
    if !estate_edit && !edit {
        vault.put(NEW_PATH, &gate_note(lineage, "", "Later edited text."));
        let later = fixture.service.check_vault_now();
        assert_eq!(later, ReconcileReport { sync_count: 1, ..Default::default() });
    }
    fixture.service.stop();
    if estate_edit {
        assert_eq!(report.conflicts_resolved, 1);
        assert_eq!(fixture.service.pending_conflicts(), vec![ResidentConflict::new(lineage, NEW_PATH.into(), ESTATE.into(), NOW)]);
    } else if edit {
        assert_eq!(report.sync_count, 1);
        assert_eq!(fixture.service.pending_conflicts(), vec![]);
        assert_eq!(fixture.contents("gate/conflicts/human-path"), vec!["# Conflict gate note\nVault edit text."]);
        assert_eq!(fixture.lineage_contents(lineage), vec![ORIGINAL]);
    } else {
        assert_eq!(report.conflicts_resolved, 0);
        assert_eq!(fixture.service.pending_conflicts(), vec![]);
        assert_eq!(original_contents, vec![ORIGINAL]);
        assert_eq!(path_contents, Vec::<String>::new());
    }
}

#[test]
fn conflict_control_vault_rename_with_edit() { assert_path_change(false, true, false); }

#[test]
fn conflict_control_vault_copy_with_edit() { assert_path_change(true, true, false); }

#[test]
fn conflict_control_vault_path_change_without_edit() {
    for copy in [false, true] { assert_path_change(copy, false, false); }
}

#[test]
fn conflict_gate_vault_path_change_with_estate_edit() {
    for copy in [false, true] {
        for edit in [false, true] { assert_path_change(copy, edit, true); }
    }
}
