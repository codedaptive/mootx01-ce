// CommunityReviewCoordinator.swift
// Durable review session state management (CORE-05): the actor's stored state, init and sidecar keys.
//
// ARCHITECTURE
// ────────────────────────────────────────────────────────────────────────
// This actor owns the review-state.json sidecar and mediates all review
// mutations. It uses the daemon host's open handle and GLK verbs for reading
// drawers and applying reversible actions.
//
// FAIL-CLOSED RULES (CORE-05)
// ────────────────────────────────────────────────────────────────────────
// • apply on unknown sessionID          → staleSession
// • apply on unknown actionID           → refused(action-refused)
// • apply on already-applied actionID   → alreadyApplied (idempotent retry)
// • apply after estate changed          → staleSession (fingerprint mismatch)
// • apply when conflict exists          → conflict(action-conflict)
// • reverse on non-applied action       → refused(action-refused)
// • reverse on already-reversed action  → refused(action-refused)
// • reverse_duplicate on unknown group  → refused(action-refused)
// • complete on unknown session         → refused(action-refused)
// • complete on already-completed       → refused(action-refused)
// • zero partial mutation on any refusal — the sidecar is never written
//   if the operation is refused.
// • sidecar write fails                 → failed(unexpected-failure), and
//   blocked(unexpected-failure) for review_session (S-648): a call whose
//   write failed is never answered as written.
//
// STALENESS DETECTION
// ────────────────────────────────────────────────────────────────────────
// When apply/reverse/resolve is called, the coordinator re-computes the
// current estate fingerprint and compares it to the session's stored
// sourceEstateState. A mismatch means the estate changed — the session is
// stale. Dashboard never checks. review_session checks the in-progress
// session it would resume: a stale one, or one whose stored generatedAt
// cannot be read, is removed and replaced by a new session generated now and
// stored, so the session it answers with has the estate's current
// fingerprint and apply does not refuse its actions as staleSession. Resolve validates its group first, and
// a group id derives from the session id, which derives from the
// fingerprint: so for resolve a changed estate already fails the group check
// and answers refused("action-refused"); its own staleness check is reached
// only when the fingerprints match.
//
// CONFLICT DETECTION
// ────────────────────────────────────────────────────────────────────────
// A conflict is returned when applying an action that has been applied
// AND then reversed, AND the current estate fingerprint differs from the
// session's sourceEstateState. The reasoning: the action's effect has been
// undone but the estate has changed, so re-applying would produce an
// unpredictable result.
// Exception: if the estate has NOT changed, re-applying a reversed action
// succeeds normally (the reversal is idempotent from the estate's perspective).
//
// COMPLETION RECEIPT DURABILITY
// ────────────────────────────────────────────────────────────────────────
// The receipt is stored in the sidecar at completion time. A new coordinator
// instance (fresh daemon start) reads the sidecar and reconstructs the receipt
// from persisted fields — the receipt survives restarts.
//
// The review-state.json sidecar shape: CommunityReviewCoordinator+Sidecar.swift.

import Foundation

/// Manages durable review session state and mediates all review mutations.
///
/// Construct one instance per daemon and inject it into `CommunityContractDispatch`.
/// In production the layout URL is `~/Library/Application Support/MOOTx01/`; tests
/// use a per-test temp directory.
///
/// The actor is safe to share across concurrent tool calls — actor isolation
/// serializes all mutable state (estate connection, sidecar file).
public actor CommunityReviewCoordinator: Sendable {

    // MARK: - Properties

    /// The daemon's shared estate host: the catalog record it names and the
    /// one open every coordinator shares.
    let host: CommunityEstateHost

    /// The daemon's state directory — parent of review-state.json.
    public let layoutURL: URL

    /// The sidecar key of a session: its id scoped to the caller unlock it
    /// was built under. Two unlocks can see the same drawers and so derive
    /// the same session id from the engine; the scope keeps their sessions
    /// apart.
    static func sidecarKey(_ sessionID: String, _ unlock: CommunityReviewUnlock) -> String {
        "\(sessionID)@\(unlock.sidecarScope)"
    }

    /// The sessions in `state` built under `unlock`, keyed by session id.
    static func sessions(in state: PersistedReviewState,
                                 for unlock: CommunityReviewUnlock) -> [(id: String, session: PersistedSession)] {
        let suffix = "@\(unlock.sidecarScope)"
        return state.sessions.compactMap { key, session in
            key.hasSuffix(suffix) ? (String(key.dropLast(suffix.count)), session) : nil
        }
    }

    // Derived paths: computed on access, never stored, because paths are not state.
    var estateURL: URL { host.record.databaseURL }
    var reviewStateURL: URL { layoutURL.appendingPathComponent("review-state.json") }

    // MARK: - Init

    /// Construct a coordinator over the daemon's shared estate host.
    ///
    /// - Parameters:
    ///   - host: The estate host; its record names the estate and its open is
    ///     the one every coordinator shares.
    ///   - layoutURL: The daemon's state directory, which contains (or will
    ///     contain) `review-state.json`. Must already exist.
    public init(host: CommunityEstateHost, layoutURL: URL) {
        self.host = host
        self.layoutURL = layoutURL
    }
}
