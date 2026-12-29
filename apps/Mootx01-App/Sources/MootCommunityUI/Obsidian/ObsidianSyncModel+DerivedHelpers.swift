import Foundation

extension ObsidianSyncModel {
    // MARK: - Derived helpers (view-layer convenience; no business logic)

    /// Whether the retry control should be offered to the user.
    ///
    /// Requirement 6 (verbatim): "Retry is offered only for retryable conditions."
    /// This is a purely structural test against the current `syncStatus`; the model
    /// does not contact the daemon to evaluate retryability.
    public var isRetryAvailable: Bool {
        guard let status = syncStatus else { return false }
        switch status {
        case .interrupted(_, let retryable): return retryable
        case .failed(_, let retryable):      return retryable
        default:                              return false
        }
    }
}
