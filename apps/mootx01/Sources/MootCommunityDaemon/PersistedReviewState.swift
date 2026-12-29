// PersistedReviewState.swift
// The review-state.json sidecar file shape: sessions keyed by session id and unlock scope (LOCUSKIT_SPEC § B-8c).

/// Top-level sidecar file shape. Each key is a session id scoped to the
/// caller unlock the session was built under
/// (`CommunityReviewCoordinator.sidecarKey`), so callers at different unlocks
/// never read, act on or complete each other's sessions (LOCUSKIT_SPEC
/// § B-8c). A key written before sessions were scoped (a bare session id)
/// matches no unlock: such a session is not resumed, and its review kind is
/// due again.
struct PersistedReviewState: Codable, Sendable {
    var sessions: [String: PersistedSession]
}
