// codechi:test zit
use crate::resident::blocked_vault_import::BlockedVaultImport;
use crate::BlockedVaultImportReason;

#[test]
fn blocked_import_preserves_path_and_detection_time() {
    let event = BlockedVaultImport::new("Projects/rejected.md".into(), 5678);
    assert_eq!(event.vault_path, "Projects/rejected.md");
    assert_eq!(event.detected_at, 5678);
    assert_eq!(event.reason, BlockedVaultImportReason::ScreenRejected);
}

#[test]
fn blocked_import_with_reason_preserves_reason() {
    let event = BlockedVaultImport::with_reason("note.md".into(), 5678, BlockedVaultImportReason::ImportedWithoutStamp);
    assert_eq!(event, BlockedVaultImport {
        vault_path: "note.md".into(), detected_at: 5678,
        reason: BlockedVaultImportReason::ImportedWithoutStamp,
    });
}
