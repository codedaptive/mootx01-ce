use std::sync::{atomic::{AtomicBool, Ordering}, Arc};

use locus_kit::adjectives::AdjectiveExportability;
use vault_kit::test_seams::{ImportStage, MemoryVault, ResidentServiceSeams};

use super::resident_support::{gate_note, seeded_gate, ResidentFixture, GATE_PATH, NOW};

#[test]
fn resident_imports_note_created_during_startup_import() {
    let vault = Arc::new(MemoryVault::new());
    vault.put("seed.md", "Seed note.");
    let fixture = ResidentFixture::new(&vault);
    let hook_vault = Arc::clone(&vault);
    let inserted = AtomicBool::new(false);
    fixture.service.set_import_hook(Some(Arc::new(move |stage| {
        if stage == ImportStage::BeforeImport && !inserted.swap(true, Ordering::SeqCst) {
            hook_vault.put("startup-window.md", "Note created during startup import.");
        }
    })));

    fixture.service.start().unwrap();
    assert_eq!(fixture.contents("startup-window"), vec!["Note created during startup import."]);
    fixture.service.stop();
}

#[test]
fn resident_startup_export_records_conflict_for_edit_in_startup_window() {
    let vault = Arc::new(MemoryVault::new());
    let fixture = ResidentFixture::new(&vault);
    let lineage = seeded_gate(&fixture, &vault);
    fixture.service.stop();
    fixture.capture("# Conflict gate note\nEstate edit text.", Some(lineage), AdjectiveExportability::Public, NOW - 1_000);
    let hook_vault = Arc::clone(&vault);
    let inserted = AtomicBool::new(false);
    fixture.service.set_import_hook(Some(Arc::new(move |stage| {
        if stage == ImportStage::BeforeImport && !inserted.swap(true, Ordering::SeqCst) {
            hook_vault.put(GATE_PATH, &gate_note(lineage, "", "Vault edit text."));
        }
    })));

    fixture.service.start().unwrap();
    fixture.service.stop();

    let conflicts = fixture.service.pending_conflicts();
    assert_eq!(conflicts.len(), 1);
    assert_eq!(conflicts[0].lineage_id, lineage);
    assert_eq!(conflicts[0].vault_path, GATE_PATH);
    assert_eq!(fixture.believed(lineage), vec!["# Conflict gate note\nEstate edit text."]);
    assert!(vault.read(GATE_PATH).is_some_and(|text| text.contains("Estate edit text.")));
}

#[test]
fn resident_startup_imports_vault_edit_made_in_startup_window() {
    let vault = Arc::new(MemoryVault::new());
    let fixture = ResidentFixture::new(&vault);
    let lineage = seeded_gate(&fixture, &vault);
    fixture.service.stop();
    let hook_vault = Arc::clone(&vault);
    let inserted = AtomicBool::new(false);
    fixture.service.set_import_hook(Some(Arc::new(move |stage| {
        if stage == ImportStage::BeforeImport && !inserted.swap(true, Ordering::SeqCst) {
            hook_vault.put(GATE_PATH, &gate_note(lineage, "", "Vault edit text."));
        }
    })));

    fixture.service.start().unwrap();
    fixture.service.stop();

    assert_eq!(fixture.believed(lineage), vec!["# Conflict gate note\nVault edit text."]);
    assert!(vault.read(GATE_PATH).is_some_and(|text| text.contains("Vault edit text.")));
    assert_eq!(fixture.service.pending_conflicts(), vec![]);
}
