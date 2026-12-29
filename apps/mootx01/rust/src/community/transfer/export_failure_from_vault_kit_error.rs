//! `impl From<VaultKitError> for ExportFailure`: VaultKit's export error as
//! the transfer estate reports it. Its tests are in export_failure_tests.rs.

use vault_kit::VaultKitError;

use super::export_failure::ExportFailure;

impl From<VaultKitError> for ExportFailure {
    fn from(error: VaultKitError) -> Self {
        match error {
            VaultKitError::ExportTargetExists(_) => Self::TargetExists,
            _ => Self::Estate,
        }
    }
}
