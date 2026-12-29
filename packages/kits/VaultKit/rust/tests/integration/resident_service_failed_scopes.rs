use std::sync::Arc;
use locus_kit::adjectives::AdjectiveExportability;
use vault_kit::{test_seams::{ImportStage, MemoryVault, ResidentServiceSeams}, DrawerMapping, ReconcileReport};
use super::resident_support::{ResidentFixture, NOW};

#[test]
fn resident_merges_failed_import_paths() {
    let vault = MemoryVault::new();
    vault.put("first.md", "First original.");
    vault.put("second.md", "Second original.");
    vault.put("unchanged.md", "Unchanged vault-only note.");
    let fixture = ResidentFixture::new(&vault);
    fixture.service.start().unwrap();
    vault.set_unreadable("unchanged.md", true);
    vault.put("first.md", "First edit.");
    vault.set_unreadable("first.md", true);
    assert_eq!(fixture.service.check_vault_now(), ReconcileReport::default());
    vault.put("second.md", "Second edit.");
    vault.set_unreadable("second.md", true);
    assert_eq!(fixture.service.check_vault_now(), ReconcileReport::default());
    vault.set_unreadable("first.md", false);
    vault.set_unreadable("second.md", false);
    fixture.service.export_estate_now();
    fixture.service.stop();
    assert_eq!(fixture.believed(DrawerMapping::lineage_id("first")), vec!["First edit."]);
    assert_eq!(fixture.believed(DrawerMapping::lineage_id("second")), vec!["Second edit."]);
    assert_eq!(fixture.service.pending_conflicts(), vec![]);
}

#[test]
fn resident_retries_failed_vault_import_without_new_delta() {
    let vault = MemoryVault::new();
    vault.put("note.md", "Original note.");
    let fixture = ResidentFixture::new(&vault);
    fixture.service.start().unwrap();
    let control = fixture.capture(
        "# Estate-only retry control\nEstate original body.",
        None,
        AdjectiveExportability::Public,
        NOW - 2_000,
    );
    let control_path = "gate/conflicts/estate-only-retry-control.md";
    assert_eq!(fixture.service.export_estate_now(), ReconcileReport { sync_count: 1, ..Default::default() });
    let control_before = vault.read(control_path);
    assert!(control_before.as_ref().is_some_and(|text| text.contains("Estate original body.")));
    assert_eq!(fixture.service.check_vault_now(), ReconcileReport::default());

    vault.put("note.md", "Vault edit text.");
    vault.set_unreadable("note.md", true);
    assert_eq!(fixture.service.check_vault_now(), ReconcileReport::default());
    fixture.capture(
        "# Estate-only retry control\nEstate edit text.",
        Some(control.lineage_id),
        AdjectiveExportability::Public,
        NOW - 1_000,
    );
    assert_eq!(fixture.service.export_estate_now(), ReconcileReport::default());
    assert_eq!(vault.read(control_path), control_before);
    assert_eq!(fixture.believed(DrawerMapping::lineage_id("note")), vec!["Original note."]);

    vault.set_unreadable("note.md", false);
    assert_eq!(fixture.service.check_vault_now(), ReconcileReport::default());
    assert_eq!(fixture.service.export_estate_now(), ReconcileReport { sync_count: 1, ..Default::default() });
    fixture.service.stop();
    assert_eq!(fixture.believed(DrawerMapping::lineage_id("note")), vec!["Vault edit text."]);
    assert_eq!(vault.read("note.md"), Some("Vault edit text.".into()));
    assert!(vault.read(control_path).is_some_and(|text| text.contains("Estate edit text.")));
    assert_eq!(fixture.service.pending_conflicts(), vec![]);
}

#[test]
fn resident_retries_when_screened_text_changes_before_import() {
    let vault = Arc::new(MemoryVault::new());
    let fixture = ResidentFixture::new(&vault);
    fixture.service.start().unwrap();
    vault.put("changing.md", "Before re-read.");
    let change = Arc::clone(&vault);
    fixture.service.set_import_hook(Some(Arc::new(move |stage| {
        if stage == ImportStage::BeforeLineageLookup {
            change.put("changing.md", "After re-read.");
        }
    })));
    assert_eq!(fixture.service.check_vault_now(), ReconcileReport::default());
    let before_retry = fixture.contents("changing");
    fixture.service.set_import_hook(None);
    fixture.service.export_estate_now();
    fixture.service.stop();
    assert_eq!(before_retry, Vec::<String>::new());
    assert_eq!(fixture.believed(DrawerMapping::lineage_id("changing")), vec!["After re-read."]);
}
