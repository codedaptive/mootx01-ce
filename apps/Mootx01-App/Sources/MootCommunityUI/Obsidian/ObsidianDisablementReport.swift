import Foundation

// MARK: - ObsidianDisablementReport

/// CONTRACT-05: The daemon's report after a disable-sync request.
///
/// Requirement 7 (verbatim): "Disabling synchronization does not claim that
/// data was removed unless the daemon reports removal."
///
/// The model MUST show `.disabledOnly` unless the daemon explicitly returns
/// `.disabledAndRemoved`. The model never infers data removal independently.
public enum ObsidianDisablementReport: Sendable, Equatable {
    /// Sync was disabled. The daemon did NOT report that local data was removed.
    case disabledOnly
    /// Sync was disabled AND the daemon explicitly reports that local data was
    /// removed.
    case disabledAndRemoved
    /// The disable operation failed.
    case failed(reason: String)
}
