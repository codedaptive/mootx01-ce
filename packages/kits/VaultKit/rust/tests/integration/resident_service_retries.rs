use vault_kit::{test_seams::{MemoryVault, ResidentServiceSeams}, ReconcileReport};

use super::resident_support::ResidentFixture;

#[test]
fn startup_resync_imports_vault_notes() {
    let vault = MemoryVault::new();
    vault.put("Existing.md", "# Existing note\nThis was here before the service started.");
    let fixture = ResidentFixture::new(&vault);
    fixture.service.start().unwrap();
    fixture.service.stop();
    assert_eq!(fixture.contents("Existing"), vec!["# Existing note\nThis was here before the service started."]);
}

#[test]
fn resident_retries_failed_full_vault_import() {
    let vault = MemoryVault::new();
    vault.put("offline.md", "Offline vault note.");
    vault.set_unreadable("offline.md", true);
    let fixture = ResidentFixture::new(&vault);
    fixture.service.start().unwrap();
    assert_eq!(fixture.contents("offline"), Vec::<String>::new());
    vault.put("changed.md", "New watcher note.");
    vault.set_unreadable("changed.md", true);
    assert_eq!(fixture.service.check_vault_now(), ReconcileReport::default());
    vault.set_unreadable("offline.md", false);
    vault.set_unreadable("changed.md", false);
    assert_eq!(fixture.service.check_vault_now(), ReconcileReport::default());
    fixture.service.export_estate_now();
    fixture.service.stop();
    assert_eq!(fixture.contents("offline"), vec!["Offline vault note."]);
    assert_eq!(fixture.contents("changed"), vec!["New watcher note."]);
}
