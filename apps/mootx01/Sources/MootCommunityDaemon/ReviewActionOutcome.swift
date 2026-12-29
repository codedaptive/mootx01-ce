// ReviewActionOutcome.swift
// Result of review_apply, review_reverse and review_resolve_duplicate (CORE-05); wire discriminator "outcome".

/// Result of review_apply, review_reverse, and review_resolve_duplicate.
public enum ReviewActionOutcome: Sendable {
    /// The action was applied (or reversed, or duplicate resolved) successfully.
    case applied
    /// A duplicate resolution tombstoned some older drawers and kept or
    /// skipped others: a drawer the estate refused because it was ever
    /// accepted (LOCUSKIT_SPEC § S-3) or a lineage sibling an expunge kept
    /// (named in `keptMemoryIDs`, lowercased), or a record outside the
    /// caller's unlock (counted in `skippedCount`, never named, § B-8c). The
    /// group is resolved. Only review_resolve_duplicate returns it; the JSON key
    /// `skippedCount` sits beside `keptMemoryIDs`.
    case partiallyApplied(keptMemoryIDs: [String], skippedCount: Int)
    /// This exact action was already applied (idempotent retry).
    case alreadyApplied
    /// The session is stale — the estate changed since the session was generated.
    case staleSession
    /// The action conflicts with the current estate or session state.
    case conflict(reason: String)
    /// The action was refused (e.g., reversal not available, action not found).
    case refused(reason: String)
    /// An unexpected internal failure prevented the action.
    case failed(reason: String)
}
