use vault_kit::test_seams::{MemoryVault, ResidentServiceSeams};
use vault_kit::{BlockedVaultDeletion, BlockedVaultImport, ReconcileReport};

use super::resident_service_lifecycle::{service, NOW};

#[test]
fn deleted_vault_note_is_blocked_once() {
    let files = MemoryVault::new();
    files.put("Notes/a.md", "A note");
    let service = service(&files);
    service.start().unwrap();
    files.remove("Notes/a.md");
    assert_eq!(service.check_vault_now(), ReconcileReport {
        vault_deletions_blocked: 1, ..Default::default()
    });
    let expected = vec![BlockedVaultDeletion::new("Notes/a.md".into(), 1_700_000_000_000)];
    assert_eq!(service.blocked_deletions(), expected);
    assert_eq!(service.check_vault_now(), ReconcileReport::default());
    assert_eq!(service.blocked_deletions(), expected);
    service.stop();
}

#[test]
fn estate_export_drains_vault_deletions() {
    let files = MemoryVault::new();
    files.put("Notes/a.md", "A note");
    let service = service(&files);
    service.start().unwrap();
    files.remove("Notes/a.md");
    assert_eq!(service.export_estate_now(), ReconcileReport {
        sync_count: 0, vault_deletions_blocked: 1, ..Default::default()
    });
    service.stop();
}

#[test]
fn shell_imports_public_changes_and_records_rejected_changes() {
    let files = MemoryVault::new();
    files.put("Notes/private.md", "---\nexportability: private\n---\nPrivate note");
    files.put("Notes/plain.md", "Plain note");
    let service = service(&files);
    service.start().unwrap();
    files.put("Notes/private.md", "---\nexportability: private\n---\nPrivate note, edited");
    files.put("Notes/plain.md", "Plain note, edited");
    assert_eq!(service.check_vault_now(), ReconcileReport { sync_count: 1, ..Default::default() });
    assert!(service.pending_conflicts().is_empty());
    assert_eq!(service.blocked_imports(), vec![
        BlockedVaultImport::new("Notes/private.md".into(), NOW),
        BlockedVaultImport::new("Notes/private.md".into(), NOW),
    ]);
    assert_eq!(service.check_vault_now(), ReconcileReport::default());
    service.stop();
}
