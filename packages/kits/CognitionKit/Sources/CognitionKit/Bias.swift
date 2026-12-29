import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit

/// Bias — the conscious "what you lean toward and away from" recipe
/// (Lens 4, Preference & judgment). Three signals over the estate:
///   - REPRESENTATION: each room's share of the active set vs a
///     reference, signed (NeuronKit `representationBias`).
///     Over-weighted = bias FOR; under-weighted or absent = bias AGAINST.
///   - DISMISSAL: each room's withdrawal rate, meaning what you actively
///     take back. A high rate is "bias against" you enacted, not just absence.
///   - LEARNED PREFERENCE: a Bradley-Terry utility per room, fitted from
///     CURATION choices (confirmations as endorsements, withdrawals as
///     dismissals; NeuronKit `learnedPreference`). This is preference
///     revealed by curation, unlike representation's capture-volume share.
///     A room captured heavily but never confirmed ranks high in
///     representation and low here: "what you actually keep vs what
///     merely accumulates."
///
/// Layer discipline (SPEC § 7 B-1/B-2): pure sequencing. Three recalls
/// via GLK (active, confirmed, withdrawn), then NeuronKit
/// `representationBias` and `learnedPreference`. Read-only (B-6, I-6).
public enum Bias {

    /// Unconfirmed admits freshly-captured rows (suppresses the default
    /// user-confirmed ceiling); the state filter selects active vs
    /// withdrawn.
    private static func frame(for state: State) -> LocusKit.RecallFrame {
        LocusKit.RecallFrame(filterChain: [.unconfirmed, .state(state)])
    }

    /// The endorsement signal: rows the user confirmed (still active),
    /// the complement of the unconfirmed frame above.
    private static var confirmedFrame: LocusKit.RecallFrame {
        LocusKit.RecallFrame(filterChain: [.userConfirmed, .state(.active)])
    }

    /// ParentNodeId → drawer count over a recalled set.
    private static func roomCounts(_ drawers: [Drawer]) -> [String: Double] {
        drawers.reduce(into: [:]) { counts, drawer in
            counts[drawer.parentNodeId, default: 0] += 1
        }
    }

    /// Compute the estate's representation bias (active rooms vs
    /// `reference`), dismissal rates (withdrawn rooms), and learned
    /// preference (Bradley-Terry over confirmations vs withdrawals).
    /// Read-only; a recall failure propagates.
    ///
    /// - Parameter now: Caller-supplied timestamp. Every GLK recall the
    ///   recipe makes runs at it, and NeuronKit's `learnedPreference` stamps
    ///   the Bradley-Terry telemetry with it. This recipe never reads the clock.
    public static func run(
        kit: GeniusLocusKit,
        handle: EstateHandle,
        reference: [(label: String, mass: Double)],
        now: Date
    ) async throws -> BiasReport {
        try await run(reads: kit, handle: handle, reference: reference, now: now)
    }

    /// Compute representation bias, dismissal rates, and learned preference through the supplied reads.
    static func run(
        reads: some RecipeEstateReads,
        handle: EstateHandle,
        reference: [(label: String, mass: Double)],
        now: Date
    ) async throws -> BiasReport {
        let active = try await reads.recall(handle, frame(for: .active), now: now)
        let confirmed = try await reads.recall(handle, confirmedFrame, now: now)
        let withdrawn = try await reads.recall(handle, frame(for: .withdrawn), now: now)

        let activeByRoom = roomCounts(active)
        // Sorted parentNodeId keys give a deterministic category order.
        let activeCounts = activeByRoom.keys.sorted().map { (label: $0, mass: activeByRoom[$0]!) }
        let biases = NeuronKit.representationBias(estate: activeCounts, reference: reference)
        let biasedFor = biases.filter { $0.bias > 0 }
        let biasedAgainst = biases.filter { $0.bias < 0 }

        // Dismissal: withdrawn / (active + withdrawn) per parentNodeId,
        // most-dismissed first, ties by ascending nodeId.
        let withdrawnByRoom = roomCounts(withdrawn)
        let dismissal = withdrawnByRoom
            .map { nodeId, withdrawnCount in
                DismissalRate(
                    nodeId: nodeId,
                    rate: withdrawnCount / ((activeByRoom[nodeId] ?? 0) + withdrawnCount))
            }
            .sorted { a, b in
                if a.rate != b.rate { return a.rate > b.rate }
                return a.nodeId < b.nodeId
            }

        // Learned preference: per-room curation record over the union of
        // every room in any of the three sets, so an active room that has
        // no curation yet is reported at neutral rather than omitted.
        let confirmedByRoom = roomCounts(confirmed)
        let rooms = Set(activeByRoom.keys)
            .union(confirmedByRoom.keys)
            .union(withdrawnByRoom.keys)
            .sorted()
        let records = rooms.map { room in
            PreferenceOutcomes.Record(
                label: room,
                endorsements: Int(confirmedByRoom[room] ?? 0),
                dismissals: Int(withdrawnByRoom[room] ?? 0))
        }
        let capped = PreferenceOutcomes.cappedRecords(records)
        let learned = try NeuronKit.learnedPreference(
            records: capped.map { (label: $0.label, endorsements: $0.endorsements, dismissals: $0.dismissals) },
            now: now)

        return BiasReport(
            biasedFor: biasedFor, biasedAgainst: biasedAgainst,
            dismissal: dismissal, learned: learned)
    }
}
