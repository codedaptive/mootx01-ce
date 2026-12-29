// DreamingPolicy.swift
//
// The dreaming daemon's five discovery parameters (NEURONKIT_SPEC
// § 12.5), REM-BETA's age-prune window (S-623), and the manifest
// persistence seam.
//
// The discovery parameters are stored in the estate manifest
// (NEURONKIT_SPEC § 10.1) and configured via `registerDreamingPolicy()`. Policy
// persistence flows through the `DreamingPolicyStore` seam: the daemon
// loads and saves through this protocol. The production adapter
// `EstateManifestPolicyStore` binds it to the estate manifest via the
// GLK estate verb surface (B-1: NeuronKit reaches the substrate only
// through estate verbs). Tests inject an in-memory store and assert
// the round-trip.

import Foundation

/// The dreaming daemon's discovery parameters.
///
/// Defaults are the spec defaults (NEURONKIT_SPEC § 12.5, § 12.6, § 9 C-1) except
/// `eventObservationThreshold`, whose default 1 implements C-1's
/// `pending_count > 0` gate. A candidate
/// association must clear `minConfidence` and have been observed at least
/// `minAttempts` times before it is emitted, and the reward signal is
/// thresholded at `minSuccessRate`. `betaPruneWindowSeconds` sets how long
/// REM-BETA keeps an unconfident pair that is not co-recalled again.
public struct DreamingPolicy: Sendable, Equatable {

    /// Reward threshold above which a derived reward counts as a
    /// positive (success) signal in the contrastive score. Spec default
    /// 0.6. With the recall-trace reward (`RecallTraceItem.used`
    /// mapped to 1.0 / 0.0) a used row (1.0) clears this and an unused
    /// row (0.0) does not.
    public var minSuccessRate: Float

    /// Minimum contrastive confidence a candidate must reach before the
    /// daemon emits it. Spec default 0.7.
    public var minConfidence: Float

    /// Minimum number of co-recall events a candidate pair must accumulate
    /// before it is eligible to be emitted. Spec default 3.
    public var minAttempts: Int

    /// Tick cadence in milliseconds. Spec default 300_000 (300 s). The
    /// daemon fires a cycle once this interval has elapsed since the last
    /// tick. Used by `.timer` and `.hybrid` modes; ignored by `.event` mode.
    public var tickIntervalMs: Int

    /// Minimum pending dreaming-queue job count that triggers a cycle in
    /// `.event` and `.hybrid` modes. The host calls
    /// `pumpOnEvent(observationCount:now:sessionID:)` with the estate's pending job
    /// count; a cycle fires when that count is at or above this threshold,
    /// indicating the estate has accumulated enough new recall activity to
    /// warrant dreaming. Default 1, C-1's `pending_count > 0` gate: any
    /// non-zero pending count triggers the event path. In `.timer` mode this
    /// field is unused; the timer fires on cadence regardless of queue depth.
    public var eventObservationThreshold: Int

    /// Seconds a pair may go without a co-recall before REM-BETA drops it from
    /// `consolidated` and `coRecallCounts`, unless it is confident (confidence
    /// at least `minConfidence` and count at least `minAttempts`). Strict: a
    /// pair last co-recalled exactly this long ago is kept.
    public var betaPruneWindowSeconds: Double

    /// Default `betaPruneWindowSeconds`: 14 days. That is two BETA cycles and
    /// matches OMEGA's 14-day reinforcement window. An unconfident pair not
    /// co-recalled for 14 days is dropped at the next BETA, so an entry lives
    /// at most the window plus one BETA period, 21 days, after its last
    /// co-recall.
    public static let defaultBetaPruneWindowSeconds: Double = 1_209_600

    /// Designated initializer. Parameter defaults match `DreamingPolicy.default`.
    public init(
        minSuccessRate: Float = 0.6,
        minConfidence: Float = 0.7,
        minAttempts: Int = 3,
        tickIntervalMs: Int = 300_000,
        eventObservationThreshold: Int = 1,
        betaPruneWindowSeconds: Double = DreamingPolicy.defaultBetaPruneWindowSeconds
    ) {
        self.minSuccessRate = minSuccessRate
        self.minConfidence = minConfidence
        self.minAttempts = minAttempts
        self.tickIntervalMs = tickIntervalMs
        self.eventObservationThreshold = eventObservationThreshold
        self.betaPruneWindowSeconds = betaPruneWindowSeconds
    }

    /// Default policy (0.6 / 0.7 / 3 / 300_000 / 1) with the 14-day BETA
    /// prune window.
    public static let `default` = DreamingPolicy()
}
