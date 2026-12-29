// codechi:test zut
use crate::resident::blocked_vault_deletion::BlockedVaultDeletion;

#[test]
fn blocked_deletion_preserves_path_and_detection_time() {
    let event = BlockedVaultDeletion::new("Projects/gone.md".into(), 1234);
    assert_eq!(event.vault_path, "Projects/gone.md");
    assert_eq!(event.detected_at, 1234);
}
