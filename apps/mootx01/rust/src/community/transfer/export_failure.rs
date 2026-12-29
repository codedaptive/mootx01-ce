//! `ExportFailure`: why a transfer estate's export failed, as the job reason
//! needs it (Swift twin `exportJobFailureReason(for:)`). The VaultKit mapping
//! is in export_failure_from_vault_kit_error.rs and the job reason in
//! export_failure_reason.rs.

/// A target that already had an entry, kept apart from every other error so
/// the job can answer `destination-exists`; any other error is an estate
/// failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExportFailure {
    TargetExists,
    Estate,
}

#[cfg(test)] #[path = "export_failure_tests.rs"] mod tests;
