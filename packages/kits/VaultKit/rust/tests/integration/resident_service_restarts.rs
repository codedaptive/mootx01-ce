use locus_kit::adjectives::AdjectiveExportability;
use vault_kit::test_seams::{MemoryVault, ResidentServiceSeams};
use super::resident_support::{gate_note, seeded_gate, ResidentFixture, GATE_PATH, NOW};

const ESTATE: &str = "# Conflict gate note\nEstate edit text.";
const VAULT: &str = "# Conflict gate note\nVault edit text.";

#[test]
fn restart_imports_vault_edit_made_while_stopped() {
    let vault = MemoryVault::new();
    let fixture = ResidentFixture::new(&vault);
    let lineage = seeded_gate(&fixture, &vault);
    fixture.service.stop();
    vault.put(GATE_PATH, &gate_note(lineage, "", "Vault edit text."));
    fixture.service.start().unwrap();
    fixture.service.stop();
    assert_eq!(fixture.believed(lineage), vec![VAULT]);
    assert!(vault.read(GATE_PATH).is_some_and(|text| text.contains("Vault edit text.")));
    assert_eq!(fixture.service.pending_conflicts(), vec![]);
}

#[test]
fn restart_exports_agent_edit_made_while_stopped() {
    let vault = MemoryVault::new();
    let fixture = ResidentFixture::new(&vault);
    let lineage = seeded_gate(&fixture, &vault);
    fixture.service.stop();
    fixture.capture(ESTATE, Some(lineage), AdjectiveExportability::Public, NOW - 1_000);
    fixture.service.start().unwrap();
    fixture.service.stop();
    assert!(vault.read(GATE_PATH).is_some_and(|text| text.contains("Estate edit text.") && !text.contains("Estate original body.")));
    assert_eq!(fixture.believed(lineage), vec![ESTATE]);
    assert_eq!(fixture.service.pending_conflicts(), vec![]);
}

fn assert_failed_startup_recovery(watcher: bool) {
    let vault = MemoryVault::new();
    let fixture = ResidentFixture::new(&vault);
    let lineage = seeded_gate(&fixture, &vault);
    fixture.service.stop();
    fixture.capture(ESTATE, Some(lineage), AdjectiveExportability::Public, NOW - 1_000);
    vault.put("offline.md", "Offline vault note.");
    vault.set_unreadable("offline.md", true);
    fixture.service.start().unwrap();
    let after_failed_start = vault.read(GATE_PATH);
    vault.set_unreadable("offline.md", false);
    if watcher {
        vault.put("unrelated.md", "Unrelated vault note.");
        fixture.service.check_vault_now();
    }
    fixture.service.export_estate_now();
    fixture.service.stop();
    assert!(after_failed_start.is_some_and(|text| text.contains("Estate original body.")));
    if watcher { assert_eq!(fixture.contents("unrelated"), vec!["Unrelated vault note."]); }
    assert_eq!(fixture.believed(lineage), vec![ESTATE]);
    assert!(vault.read(GATE_PATH).is_some_and(|text| text.contains("Estate edit text.") && !text.contains("Estate original body.")));
}

#[test]
fn restart_retry_does_not_import_superseded_vault_body() { assert_failed_startup_recovery(false); }

#[test]
fn restart_watcher_import_does_not_import_superseded_vault_body() { assert_failed_startup_recovery(true); }
