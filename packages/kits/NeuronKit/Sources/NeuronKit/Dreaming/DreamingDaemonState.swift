// DreamingDaemonState.swift
//
// The dreaming daemon's persisted state, saved through `DreamingPolicyStore` (DreamingPolicyStore.swift).

import Foundation

/// The dreaming daemon's actor-local cycle state, captured for persistence
/// so cycle state and THETA proposal suppression survive a restart.
///
/// These fields are the daemon's mutable idempotency/cycle memory:
/// - `lastTickAt`: the timer-path cadence baseline.
/// - `proposedKeys`: keys suppressed by THETA; ALPHA ignores them so retired
///   dreamed pairs can be revived. Stored sorted for byte-stable serialization.
/// - `lastReindexVocab`: vocabulary size at the last basis retrain (−1 sentinel
///   before the first cycle establishes the baseline).
/// - `consolidated`: EWC++ consolidated confidence by candidate key.
/// - `cycleCount`: number of cycles run.
/// - `coRecallCounts`: per-pair co-recall event counts (NEURONKIT_SPEC § 12.4).
///   Keyed by the canonical pair key ("min|max" lexicographic order, same
///   format as `consolidated`). Bumped by the drain step; consumed by the decision step
///   for the `minAttempts` gate. Persisted here so counts survive restarts.
/// - `lastCoRecalledAt`: the time each pair was last co-recalled, keyed by the
///   same canonical pair key. Set by every co-recall bump; a pair in
///   `consolidated` or `coRecallCounts` with no time is stamped with the next
///   ALPHA, THETA or BETA cycle's `now`. REM-BETA's age prune reads it.
public struct DreamingDaemonState: Sendable, Equatable, Codable {
    public var lastTickAt: Date?
    public var proposedKeys: [String]
    public var lastReindexVocab: Int
    public var consolidated: [String: Float]
    public var cycleCount: Int
    /// Per-pair co-recall counts. Type is `Int` (64-bit on Apple Silicon),
    /// non-negative by convention.
    /// A negative value would indicate a logic error in the caller,
    /// not a representation issue.
    public var coRecallCounts: [String: Int]
    /// Wall-clock instant of the last REM-THETA (daily consolidation) cycle
    /// run. Nil = never run. Used by the REM dispatch table's THETA due-check
    /// to gate on the 24 h cadence. Persisted via /manifest-backed daemon state so the
    /// due-check survives daemon restarts — a stdio-only estate still consolidates
    /// on its next invocation. `decodeIfPresent` keeps older persisted
    /// states loading cleanly when this field is absent.
    public var lastThetaRunAt: Date?
    /// Wall-clock instant of the last REM-BETA (weekly prune) cycle run.
    /// Nil = never run. Driven by `runBetaCycle`. Persisted alongside
    /// THETA and OMEGA.
    public var lastBetaRunAt: Date?
    /// Wall-clock instant of the last REM-OMEGA (biweekly retire) cycle run.
    /// Nil = never run. Driven by `runOmegaCycle`. Persisted alongside
    /// THETA and BETA.
    public var lastOmegaRunAt: Date?
    /// Time each pair was last co-recalled ("min|max" key). Empty in states
    /// saved before the field existed (`decodeIfPresent`).
    public var lastCoRecalledAt: [String: Date]

    public init(
        lastTickAt: Date?,
        proposedKeys: [String],
        lastReindexVocab: Int,
        consolidated: [String: Float],
        cycleCount: Int,
        coRecallCounts: [String: Int] = [:],
        lastThetaRunAt: Date? = nil,
        lastBetaRunAt: Date? = nil,
        lastOmegaRunAt: Date? = nil,
        lastCoRecalledAt: [String: Date] = [:]
    ) {
        self.lastTickAt = lastTickAt
        self.proposedKeys = proposedKeys
        self.lastReindexVocab = lastReindexVocab
        self.consolidated = consolidated
        self.cycleCount = cycleCount
        self.coRecallCounts = coRecallCounts
        self.lastThetaRunAt = lastThetaRunAt
        self.lastBetaRunAt = lastBetaRunAt
        self.lastOmegaRunAt = lastOmegaRunAt
        self.lastCoRecalledAt = lastCoRecalledAt
    }

    /// Custom decoder for forward/backward compatibility: optional and newer
    /// fields use `decodeIfPresent` so older persisted states still load cleanly.
    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        self.lastTickAt = try c.decodeIfPresent(Date.self, forKey: .lastTickAt)
        self.proposedKeys = try c.decode([String].self, forKey: .proposedKeys)
        self.lastReindexVocab = try c.decode(Int.self, forKey: .lastReindexVocab)
        self.consolidated = try c.decode([String: Float].self, forKey: .consolidated)
        self.cycleCount = try c.decode(Int.self, forKey: .cycleCount)
        self.coRecallCounts = try c.decodeIfPresent([String: Int].self, forKey: .coRecallCounts) ?? [:]
        self.lastThetaRunAt = try c.decodeIfPresent(Date.self, forKey: .lastThetaRunAt)
        self.lastBetaRunAt = try c.decodeIfPresent(Date.self, forKey: .lastBetaRunAt)
        self.lastOmegaRunAt = try c.decodeIfPresent(Date.self, forKey: .lastOmegaRunAt)
        self.lastCoRecalledAt = try c.decodeIfPresent([String: Date].self, forKey: .lastCoRecalledAt) ?? [:]
    }
}
