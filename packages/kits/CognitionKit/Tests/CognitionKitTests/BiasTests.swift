import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import PersistenceKit
import PersistenceKitInMemory
@testable import CognitionKit
import CognitionKitTestSupport

/// Fixed capture instant keeps fixture filing times deterministic.
private let biasCaptureNow = Date(timeIntervalSince1970: 1_800_000_000)

/// Bias — preference lens (category 4, SPEC § 4.2). Three honest
/// signals over the estate: REPRESENTATION (room share vs a reference,
/// signed), DISMISSAL (per-room withdrawal rate — bias against you
/// enacted), and LEARNED PREFERENCE (Bradley-Terry over confirmations
/// as endorsements and withdrawals as dismissals — what you actually
/// keep vs what merely accumulates). Read-only over scripted recall results.
/// Swift peer of run_bias.
@Suite("BiasTests")
struct BiasTests {

    /// Caller-supplied clock for every `Bias.run` in this suite. A fixed epoch
    /// keeps the run deterministic; the recipe never reads the wall clock.
    private let now = Date(timeIntervalSince1970: 1_700_000_000)

    private func reads(active: [Drawer], confirmed: [Drawer], withdrawn: [Drawer]) -> RecipeEstateReadsFake {
        RecipeEstateReadsFake(recallFrame: { _, frame in
            guard frame.filterChain.count == 2 else { return [] }
            switch (frame.filterChain[0], frame.filterChain[1]) {
            case (.unconfirmed, .state(.active)): return active
            case (.userConfirmed, .state(.active)): return confirmed
            case (.unconfirmed, .state(.withdrawn)): return withdrawn
            default: return []
            }
        })
    }

    // CK-BI-1: the estate over-weights philosophy and never touches
    // finance; against a balanced reference, philosophy is bias-for and
    // finance is the most-avoided bias-against.
    @Test("over-weighted room is for; never-captured room is most avoided")
    func forAndAgainstRepresentation() async throws {
        try await withSharedCognitionLock {
            let handle = makeTestHandle()
            let philosophyNodeId = "philosophy", cookingNodeId = "cooking"
            let active = (0..<4).map { _ in makeTestDrawer(parentNodeId: philosophyNodeId, filedAt: biasCaptureNow) }
                + [makeTestDrawer(parentNodeId: cookingNodeId, filedAt: biasCaptureNow)]
            let fake = reads(active: active, confirmed: [], withdrawn: [])

            // Reference uses parentNodeIds for captured rooms; "never-captured-node"
            // has no matching parentNodeId and appears as bias-against.
            let report = try await Bias.run(
                reads: fake, handle: handle,
                reference: [(philosophyNodeId, 1.0), (cookingNodeId, 1.0), ("never-captured-node", 1.0)],
                now: now)

            #expect(report.biasedFor.contains { $0.label == philosophyNodeId },
                    "over-weighted → for")
            #expect(report.biasedAgainst.contains { $0.label == "never-captured-node" },
                    "never-captured → against")
            #expect(report.biasedAgainst.last?.label == "never-captured-node",
                    "never-captured is the most avoided (last by bias)")
        }
    }

    // CK-BI-2: withdrawing memories from a room registers a dismissal
    // rate — "bias against" you enacted.
    @Test("withdrawal registers as dismissal")
    func withdrawalIsDismissal() async throws {
        try await withSharedCognitionLock {
            let handle = makeTestHandle()
            let doubtsNodeId = "doubts"
            let active = (0..<2).map { _ in makeTestDrawer(parentNodeId: doubtsNodeId, filedAt: biasCaptureNow) }
            let withdrawn = [makeTestDrawer(parentNodeId: doubtsNodeId, filedAt: biasCaptureNow,
                                             adjectiveBitmap: Int64(State.withdrawn.rawValue))]
            let fake = reads(active: active, confirmed: [], withdrawn: withdrawn)

            let report = try await Bias.run(
                reads: fake, handle: handle, reference: [(doubtsNodeId, 1.0)], now: now)

            let doubts = try #require(report.dismissal.first { $0.nodeId == doubtsNodeId })
            #expect(doubts.rate > 0, "dismissal rate is positive")
        }
    }

    // CK-BI-3: learned preference reads curation choices —
    // confirming a room's memories makes it preferred, withdrawing
    // another's makes it disfavored, and an untouched room sits at
    // neutral between them.
    @Test("confirm and withdraw drive learned preference")
    func confirmAndWithdrawDriveLearnedPreference() async throws {
        try await withSharedCognitionLock {
            let handle = makeTestHandle()
            let keptNodeId = "kept", droppedNodeId = "dropped", untouchedNodeId = "untouched"
            let confirmed = (0..<3).map { _ in
                makeTestDrawer(parentNodeId: keptNodeId, filedAt: biasCaptureNow, provenance: 262144)
            }
            let withdrawn = (0..<3).map { _ in
                makeTestDrawer(parentNodeId: droppedNodeId, filedAt: biasCaptureNow,
                               adjectiveBitmap: Int64(State.withdrawn.rawValue))
            }
            let active = (0..<2).map { _ in
                makeTestDrawer(parentNodeId: untouchedNodeId, filedAt: biasCaptureNow)
            }
            let fake = reads(active: active, confirmed: confirmed, withdrawn: withdrawn)

            let report = try await Bias.run(
                reads: fake, handle: handle, reference: [(keptNodeId, 1.0)], now: now)

            // Endorsed leads, dismissed trails, neutral sits between.
            #expect(report.learned.map(\.label) == [keptNodeId, untouchedNodeId, droppedNodeId],
                    "curation orders preference")

            let kept = try #require(report.learned.first { $0.label == keptNodeId })
            let dropped = try #require(report.learned.first { $0.label == droppedNodeId })
            let untouched = try #require(report.learned.first { $0.label == untouchedNodeId })
            #expect(kept.strength > 0, "confirmed room preferred")
            #expect(dropped.strength < 0, "withdrawn room disfavored")
            #expect(abs(untouched.strength) < 1e-6, "uncurated room neutral")
            // The raw curation counts round-tripped through the recall frames.
            #expect(kept.endorsements == 3)
            #expect(dropped.dismissals == 3)
        }
    }

    // CK-BI-4
    @Test("over the room cap, the highest-signal rooms are kept")
    func overCapKeepsHighestSignalRooms() async throws {
        try await withSharedCognitionLock {
            let handle = makeTestHandle()
            let confirmed = (0..<200).map { i in
                makeTestDrawer(parentNodeId: String(format: "room-%03d", i),
                               filedAt: biasCaptureNow, provenance: 262144)
            }
            let active = [makeTestDrawer(parentNodeId: "a-uncurated", filedAt: biasCaptureNow)]
            let fake = reads(active: active, confirmed: confirmed, withdrawn: [])

            let report = try await Bias.run(
                reads: fake, handle: handle, reference: [("room-000", 1.0)], now: now)

            #expect(report.learned.count == 200)
            #expect(!report.learned.contains { $0.label == "a-uncurated" })
            #expect(Set(report.learned.map(\.label))
                    == Set((0..<200).map { String(format: "room-%03d", $0) }))
            #expect(report.learned.allSatisfy { $0.endorsements == 1 && $0.dismissals == 0 })
        }
    }
}
