// codechi:test rit
use super::*;
use vault_kit::VaultKitError;

/// The contract's reasons: an existing target is destination-exists; any
/// other VaultKit error is an estate failure whose reason is
/// unexpected-failure.
#[test]
fn vault_kit_errors_map_to_failure_and_reason() {
    let rows = [
        (VaultKitError::ExportTargetExists("/granted/out.json".into()), ExportFailure::TargetExists, "destination-exists"),
        (VaultKitError::AdapterError("refused".into()), ExportFailure::Estate, "unexpected-failure"),
    ];
    for (error, failure, reason) in rows {
        let mapped = ExportFailure::from(error);
        assert_eq!(mapped, failure);
        assert_eq!(mapped.reason(), reason);
    }
}
