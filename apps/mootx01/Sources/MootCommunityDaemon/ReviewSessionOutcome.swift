// ReviewSessionOutcome.swift
// Result of moot_community_review_session (CORE-05); wire discriminator "outcome".

/// Result of moot_community_review_session.
public enum ReviewSessionOutcome: Sendable {
    /// A session was generated or retrieved successfully. `skippedCount` is
    /// the number of review records the caller's unlock hid from it
    /// (LOCUSKIT_SPEC § B-8c, R-363): counted, never named. It travels beside
    /// the session, not inside it, so the session and its identity depend
    /// only on the drawers the caller may read.
    case session(ReviewSession, skippedCount: Int)
    /// Session generation is blocked by a reason code (e.g., daemon not ready).
    case blocked(reason: String)
}
