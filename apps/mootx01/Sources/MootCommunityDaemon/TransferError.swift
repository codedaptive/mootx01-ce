// TransferError.swift
// Errors thrown by bookmark resolution within the transfer coordinator.

// MARK: - TransferError (local to transfer coordinator)

/// Errors thrown by bookmark resolution within the transfer coordinator.
///
/// These errors do NOT use CommunityDaemonError because they are internal
/// to the transfer path and are converted to specific outcome discriminators
/// (denied{permission-revoked}) before reaching the MCP surface.
enum TransferError: Error {
    case bookmarkResolutionFailed
}
