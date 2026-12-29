// exportJobFailureReason.swift
//
// Maps an error thrown by the export job's write to its contract failure
// reason. Tests: ExportJobFailureReasonTests.

import VaultKit

/// The `failed{reason}` an export job answers for `error`.
///
/// `VaultKitError.exportTargetExists` (the write met an entry at the
/// destination: a symlink, live or broken, a file or a directory) answers
/// "destination-exists"; every other error answers "unexpected-failure", so
/// no raw error text reaches the caller.
func exportJobFailureReason(for error: Error) -> String {
    if case VaultKitError.exportTargetExists = error {
        return "destination-exists"
    }
    return "unexpected-failure"
}
