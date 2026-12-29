import Foundation

/// CONTRACT-06 / CONTRACT-08: A stable, opaque job identity.
///
/// Requirement 5: running jobs remain identifiable after navigation or
/// reconnect. The ID is daemon-issued and must never be regenerated or
/// reinterpreted by the model. CONTRACT-08: stable for the job lifetime.
public struct TransferJobID: Sendable, Equatable, Hashable {
    /// Daemon-issued opaque identifier. Stable forever for this job.
    public let id: String

    public init(id: String) {
        self.id = id
    }
}
