import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit

/// Anticipate — the conscious "what tends to work" recipe (Lens 8,
/// Prediction). Learns, from the estate's memories, which capture
/// actions reach a target outcome. Each drawer is one observation:
/// action = capture channel, outcome = content kind, success =
/// user-confirmed. The observations feed NeuronKit `anticipate`
/// (SubstrateML's action-outcome matrix). "To reach Y, you tend to do X."
///
/// This is the action-outcome lens (the learned T-matrix), not the
/// explicit-tunnel successor signal in `TunnelSuccessor`. Read-only.
/// No capability gate: it sequences a recall and the action-outcome
/// model, and neither is a declared `NeuronKitCapability`.
///
/// Success is user confirmation, a live event source: the `confirm`
/// verb moves a row to user-confirmed. Differentiation needs both
/// confirmed and unconfirmed observations of the same action→outcome,
/// but one recall returns one confirmation class. The recipe therefore
/// owns that axis. It unions a confirmed recall (success = true) and an
/// unconfirmed recall (success = false), each scoped by the caller's
/// `frame` with any confirmation-level filter removed.
public enum Anticipate {

    /// Drops the confirmation-level filters from a chain. The recipe
    /// re-adds exactly one per recall, so a caller-supplied confirmation
    /// filter must not survive to conflict.
    ///
    /// Strips only the confirmation axis. The caller's access gate
    /// (`.sensitivityAtMost`) and every other scoping filter survive, so
    /// the dual recall stays bounded by the caller's clearance. `internal`
    /// (not `private`) so the invariant is testable; see
    /// `AnticipateTests.withoutConfirmationLevelPreservesSensitivity`.
    static func withoutConfirmationLevel(_ chain: [Filter]) -> [Filter] {
        chain.filter { filter in
            switch filter {
            case .userConfirmed, .automatedConfirmedOnly, .unconfirmed: return false
            default: return true
            }
        }
    }

    /// Learn from the recalled memories which capture channels (actions)
    /// reach `targetOutcome` (a content-kind raw value), top `k` with at
    /// least `minObservations` seen. Unions a confirmed recall
    /// (successes) and an unconfirmed recall (non-successes) under the
    /// caller's scope so the learned success rate differentiates.
    /// Read-only; a recall failure propagates.
    ///
    /// `now` is the caller's instant: every GLK recall the recipe makes runs
    /// at it; GLK uses it for the lanes, the fetch window and the trace stamps.
    public static func run(
        kit: GeniusLocusKit,
        handle: EstateHandle,
        frame: LocusKit.RecallFrame,
        targetOutcome: UInt8,
        k: Int,
        minObservations: UInt32,
        now: Date
    ) async throws -> [ActionPrediction] {
        try await run(reads: kit, handle: handle, frame: frame, targetOutcome: targetOutcome, k: k,
                      minObservations: minObservations, now: now)
    }

    static func run(
        reads: some RecipeEstateReads,
        handle: EstateHandle,
        frame: LocusKit.RecallFrame,
        targetOutcome: UInt8,
        k: Int,
        minObservations: UInt32,
        now: Date
    ) async throws -> [ActionPrediction] {
        let base = withoutConfirmationLevel(frame.filterChain)

        var confirmedFrame = frame
        confirmedFrame.filterChain = base + [.userConfirmed]
        var unconfirmedFrame = frame
        unconfirmedFrame.filterChain = base + [.unconfirmed]

        let confirmed = try await reads.recall(handle, confirmedFrame, now: now)
        let unconfirmed = try await reads.recall(handle, unconfirmedFrame, now: now)

        // success = whether the row is user-confirmed. The confirmed
        // recall yields the true observations; the unconfirmed recall
        // the false ones. The two sets are disjoint (confirmation ≥ 1
        // vs == 0), so no row is double-counted.
        let observations = (confirmed + unconfirmed).map { drawer in
            ActionObservation(
                action: UInt8(drawer.captureChannel.rawValue),
                outcome: UInt8(drawer.contentKind.rawValue),
                success: drawer.isUserConfirmed)
        }

        return NeuronKit.anticipate(
            observations: observations, targetOutcome: targetOutcome,
            k: k, minObservations: minObservations)
    }
}
