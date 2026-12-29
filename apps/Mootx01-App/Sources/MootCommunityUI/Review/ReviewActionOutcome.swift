import Foundation

// MARK: - ReviewActionOutcome

/// CONTRACT-04: The outcome the daemon returns for an action or resolution.
///
/// Every false-success path is structurally prohibited: if outcome is not
/// `.applied`, the model surfaces the accurate non-success case and never
/// pretends the operation succeeded.
public enum ReviewActionOutcome: Sendable, Equatable {
    /// The action was successfully applied.
    case applied
    /// The daemon reports this action was already applied (idempotent repeat).
    case alreadyApplied
    /// A duplicate resolution tombstoned some older records and kept or
    /// skipped others: a record that was once accepted (S-3), a lineage
    /// sibling the estate would not tombstone, or a record outside the
    /// caller's unlock (counted, never named; LOCUSKIT_SPEC § B-8c). The
    /// daemon lists and resolves only records within the caller's unlock. The
    /// group is resolved. The daemon returns it only for `resolveGroup`. `keptMemoryIDs` are
    /// the listed records the daemon kept; it may be empty when only skipped
    /// records made the outcome partial. `skippedCount` is how many records
    /// outside the caller's unlock were left unchanged (R-363).
    case partiallyApplied(keptMemoryIDs: [String], skippedCount: Int)
    /// A state conflict prevents the action; the associated string is the
    /// daemon's explanation.
    case conflict(String)
    /// The session state the client holds is stale; reconnect is required.
    case staleSession
    /// The daemon refused the action with an explanation.
    case refused(String)
    /// The operation failed for a system reason.
    case failed(String)
}
