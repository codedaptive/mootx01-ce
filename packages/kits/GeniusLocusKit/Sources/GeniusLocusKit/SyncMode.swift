import Foundation

// SyncMode.swift — the declared sync mode of a provisioned estate
// (provisioning overview: EstateProvisionParams.swift).

// MARK: - SyncMode

/// Sync mode for a provisioned estate.
///
/// Declares one of three sync options: no sync, CloudKit or federation.
///
/// The mode is recorded in the manifest for informational purposes. Actual
/// sync backend construction remains the caller's responsibility via
/// ConvergenceKit — GLK records the declared intent, not the live wiring.
public enum SyncMode: String, Sendable, Equatable, CaseIterable {
    /// No sync. Local-only estate.
    case none = "None"
    /// CloudKit sync.
    case cloudKit = "CloudKit"
    /// Peer-to-peer federation via ConvergenceKit.
    case federation = "Federation"
}
