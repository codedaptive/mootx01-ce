//! Four separately reported startup and poll cases share the same resident fixture.

use std::sync::{atomic::{AtomicUsize, Ordering}, Arc};

use locus_kit::adjectives::AdjectiveExportability;
use uuid::Uuid;
use vault_kit::{ResidentConflict, VaultExportManifest, test_seams::{ImportStage, MemoryVault, ResidentServiceSeams}};

use super::resident_support::{gate_note, seeded_gate, ResidentFixture, GATE_PATH, NOW};

const TRIGGER_PATH: &str = "gate/conflicts/trigger-note.md";
const OTHER_PATH: &str = "gate/conflicts/other-note.md";
const ESTATE: &str = "# Conflict gate note\nEstate edit text.";
const VAULT_BODY: &str = "# Conflict gate note\nVault edit text.";

fn setup(with_other: bool) -> (Arc<MemoryVault>, Arc<ResidentFixture>, Uuid, Uuid, Option<Uuid>) {
    let vault = Arc::new(MemoryVault::new());
    let fixture = Arc::new(ResidentFixture::new(&vault));
    let trigger = fixture.capture("# Trigger note\nTrigger original.", None, AdjectiveExportability::Public, NOW - 2_000).lineage_id;
    vault.put(TRIGGER_PATH, &format!("---\nmoot_id: {trigger}\nwing: gate\nroom: conflicts\n---\n# Trigger note\nTrigger original."));
    let other = with_other.then(|| {
        let id = fixture.capture("# Other note\nOther original.", None, AdjectiveExportability::Public, NOW - 2_000).lineage_id;
        vault.put(OTHER_PATH, &format!("---\nmoot_id: {id}\nwing: gate\nroom: conflicts\n---\n# Other note\nOther original."));
        id
    });
    let gate = seeded_gate(&fixture, &vault);
    (vault, fixture, gate, trigger, other)
}

fn trigger_edit(vault: &MemoryVault) {
    let text = vault.read(TRIGGER_PATH).unwrap().replacen("---\n", "---\ntrigger: yes\n", 1);
    vault.put(TRIGGER_PATH, &text);
}

#[test]
fn poll_export_skips_vault_only_edit_after_drain_read() {
    let (vault, fixture, gate, _, other) = setup(true);
    let before = VaultExportManifest::decode(&vault.manifest_bytes().unwrap()).unwrap().files[GATE_PATH].clone();
    trigger_edit(&vault);
    fixture.capture("# Other note\nOther estate edit.", other, AdjectiveExportability::Public, NOW - 1_000);
    let edited = gate_note(gate, "", "Vault edit text.");
    let hook_vault = Arc::clone(&vault);
    let hook_text = edited.clone();
    let calls = AtomicUsize::new(0);
    fixture.service.set_import_hook(Some(Arc::new(move |stage| {
        if stage == ImportStage::BeforeImport && calls.fetch_add(1, Ordering::SeqCst) == 0 {
            hook_vault.put(GATE_PATH, &hook_text);
        }
    })));

    let report = fixture.service.export_estate_now();
    fixture.service.set_import_hook(None);
    assert_eq!(vault.read(GATE_PATH), Some(edited));
    assert!(vault.read(OTHER_PATH).unwrap().contains("Other estate edit."));
    assert_eq!(report.sync_count, 2);
    let after = VaultExportManifest::decode(&vault.manifest_bytes().unwrap()).unwrap();
    assert_eq!(after.files.get(GATE_PATH), Some(&before));
    fixture.service.check_vault_now();
    assert_eq!(fixture.believed(gate), vec![VAULT_BODY]);
    assert_eq!(fixture.service.pending_conflicts(), vec![]);
    fixture.service.stop();
}

#[test]
fn poll_export_skips_both_sides_edit_after_drain_read() {
    let (vault, fixture, gate, _, other) = setup(true);
    trigger_edit(&vault);
    fixture.capture("# Other note\nOther estate edit.", other, AdjectiveExportability::Public, NOW - 1_000);
    let edited = gate_note(gate, "", "Vault edit text.");
    let hook_vault = Arc::clone(&vault);
    let hook_fixture = Arc::clone(&fixture);
    let hook_text = edited.clone();
    let calls = AtomicUsize::new(0);
    fixture.service.set_import_hook(Some(Arc::new(move |stage| {
        if stage == ImportStage::BeforeImport && calls.fetch_add(1, Ordering::SeqCst) == 0 {
            hook_vault.put(GATE_PATH, &hook_text);
            hook_fixture.capture(ESTATE, Some(gate), AdjectiveExportability::Public, NOW - 1_000);
        }
    })));

    fixture.service.export_estate_now();
    fixture.service.set_import_hook(None);
    assert_eq!(vault.read(GATE_PATH), Some(edited));
    fixture.service.check_vault_now();
    assert_eq!(fixture.service.pending_conflicts(), vec![ResidentConflict::new(gate, GATE_PATH.into(), ESTATE.into(), NOW)]);
    assert_eq!(fixture.believed(gate), vec![ESTATE]);
    assert!(vault.read(GATE_PATH).unwrap().contains("Estate edit text."));
    fixture.service.stop();
}

#[test]
fn startup_export_skips_vault_only_edit_after_drain_read() {
    let (vault, fixture, gate, _, _) = setup(false);
    fixture.service.stop();
    let edited = gate_note(gate, "", "Vault edit text.");
    let hook_vault = Arc::clone(&vault);
    let hook_text = edited.clone();
    let calls = AtomicUsize::new(0);
    fixture.service.set_import_hook(Some(Arc::new(move |stage| {
        if stage == ImportStage::BeforeImport {
            match calls.fetch_add(1, Ordering::SeqCst) {
                0 => trigger_edit(&hook_vault),
                1 => hook_vault.put(GATE_PATH, &hook_text),
                _ => (),
            }
        }
    })));

    fixture.service.start().unwrap();
    fixture.service.set_import_hook(None);
    assert_eq!(vault.read(GATE_PATH), Some(edited));
    fixture.service.check_vault_now();
    assert_eq!(fixture.believed(gate), vec![VAULT_BODY]);
    assert_eq!(fixture.service.pending_conflicts(), vec![]);
    fixture.service.stop();
}

#[test]
fn startup_export_skips_both_sides_edit_after_drain_read() {
    let (vault, fixture, gate, _, _) = setup(false);
    fixture.service.stop();
    fixture.capture(ESTATE, Some(gate), AdjectiveExportability::Public, NOW - 1_000);
    let edited = gate_note(gate, "", "Vault edit text.");
    let hook_vault = Arc::clone(&vault);
    let hook_text = edited.clone();
    let calls = AtomicUsize::new(0);
    fixture.service.set_import_hook(Some(Arc::new(move |stage| {
        if stage == ImportStage::BeforeImport {
            match calls.fetch_add(1, Ordering::SeqCst) {
                0 => trigger_edit(&hook_vault),
                1 => hook_vault.put(GATE_PATH, &hook_text),
                _ => (),
            }
        }
    })));

    fixture.service.start().unwrap();
    fixture.service.set_import_hook(None);
    assert_eq!(vault.read(GATE_PATH), Some(edited));
    fixture.service.check_vault_now();
    assert_eq!(fixture.service.pending_conflicts(), vec![ResidentConflict::new(gate, GATE_PATH.into(), ESTATE.into(), NOW)]);
    assert_eq!(fixture.believed(gate), vec![ESTATE]);
    assert!(vault.read(GATE_PATH).unwrap().contains("Estate edit text."));
    fixture.service.stop();
}
