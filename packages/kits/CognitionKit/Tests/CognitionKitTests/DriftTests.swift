import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import PersistenceKit
import PersistenceKitInMemory
@testable import CognitionKit
import CognitionKitTestSupport

/// Drift — surprise lens (category 5, SPEC § 4.2). Recall a set, split
/// it by event time into a before-window and an after-window, build
/// each window's distribution over rooms, and measure how far the
/// after-window has drifted (Jensen-Shannon / KL via NeuronKit
/// `drift`). "Your filing shifted across April." Read-only. The split
/// instant is taken between two capture groups, so the windows are real
/// event-time windows — no sleeps. Swift peer of run_drift.
@Suite("Drift recipe (CognitionKit)")
struct DriftRecipeTests {

    /// Shared capture and window anchor keeps temporal comparisons independent of the wall clock.
    private let fixedNow = Date(timeIntervalSince1970: 1_700_000_000)

    private var unconfirmed: LocusKit.RecallFrame {
        LocusKit.RecallFrame(filterChain: [.unconfirmed])
    }

    // CK-DR-1: filing moved rooms across the split — early drawers in
    // "study", later in "work" — registers high drift.
    //
    // Threshold note: Laplace smoothing (ε=0.5) over a 2-bin vocabulary
    // reduces the theoretical JS maximum for a 3-vs-3 disjoint partition
    // from 1.0 to ~0.457 bits. A threshold of 0.3 is meaningful (well
    // above zero drift) while remaining robust to the smoothing.
    @Test("a room shift across the split registers high drift")
    func roomShiftRegistersDrift() async throws {
        let handle = makeTestHandle()
        let splitAt = fixedNow.addingTimeInterval(1)   // between the two capture groups
        let drawers = (0..<3).map { _ in makeTestDrawer(parentNodeId: "study", filedAt: fixedNow) }
            + (0..<3).map { _ in makeTestDrawer(parentNodeId: "work", filedAt: fixedNow.addingTimeInterval(2)) }
        let fake = RecipeEstateReadsFake(recallFrame: { _, _ in drawers })

        let out = try await Drift.run(
            reads: fake, handle: handle, frame: unconfirmed, splitAt: splitAt, now: fixedNow)
        #expect((await fake.calls).filter { $0.hasPrefix("recall(frame)") && $0.hasSuffix(" now: 1700000000.0") }.count == 1,
                "every recall runs at the caller's instant")

        #expect(out.beforeCount == 3)
        #expect(out.afterCount == 3)
        #expect(out.drift.jensenShannon > 0.3, "a full room shift is high drift")
    }

    // CK-DR-2: same room across the split — no drift.
    @Test("stable filing across the split has no drift")
    func stableFilingNoDrift() async throws {
        let handle = makeTestHandle()
        let splitAt = fixedNow.addingTimeInterval(1)
        let drawers = [makeTestDrawer(parentNodeId: "study", filedAt: fixedNow),
                       makeTestDrawer(parentNodeId: "study", filedAt: fixedNow.addingTimeInterval(2))]
        let fake = RecipeEstateReadsFake(recallFrame: { _, _ in drawers })

        let out = try await Drift.run(
            reads: fake, handle: handle, frame: unconfirmed, splitAt: splitAt, now: fixedNow)

        #expect(abs(out.drift.jensenShannon) < 1e-5, "stable filing ⇒ no drift")
    }

    // CK-DR-3: a window with no drawers yields zero drift (guarded —
    // nothing to compare).
    @Test("an empty window is guarded to zero drift")
    func emptyWindowIsGuarded() async throws {
        let handle = makeTestHandle()
        let drawers = [makeTestDrawer(parentNodeId: "study", filedAt: fixedNow)]
        let fake = RecipeEstateReadsFake(recallFrame: { _, _ in drawers })
        let futureSplit = fixedNow.addingTimeInterval(3600)   // everything is "before"

        let out = try await Drift.run(
            reads: fake, handle: handle, frame: unconfirmed, splitAt: futureSplit, now: fixedNow)

        #expect(out.beforeCount == 1)
        #expect(out.afterCount == 0)
        #expect(out.drift.jensenShannon == 0)
        #expect(out.drift.klDivergence == 0)
    }

    // CK-DR-4: split on eventTime, not filedAt. All drawers are captured
    // at the fixed instant (the same filedAt for every drawer), but their explicit eventTimes
    // straddle splitAt. The before/after partition must follow eventTime.
    @Test("split uses eventTime, not filedAt (ING-01 two-clock)")
    func splitUsesEventTimeNotFiledAt() async throws {
        let handle = makeTestHandle()

        // Past event time — these should land in the before-window.
        let pastEvent = fixedNow.addingTimeInterval(-7_200)   // 2 hours ago
        // Future event time — these should land in the after-window.
        let futureEvent = fixedNow.addingTimeInterval(7_200)   // 2 hours from now
        let drawers = (0..<3).map { _ in
            makeTestDrawer(parentNodeId: "study", filedAt: fixedNow, eventTime: pastEvent)
        } + (0..<3).map { _ in
            makeTestDrawer(parentNodeId: "work", filedAt: fixedNow, eventTime: futureEvent)
        }
        let fake = RecipeEstateReadsFake(recallFrame: { _, _ in drawers })

        // splitAt equals every filedAt (the same fixed ingest instant),
        // so a filedAt split would misclassify all drawers into after.
        // An eventTime split correctly yields 3 before, 3 after.
        let splitAt = fixedNow
        let out = try await Drift.run(
            reads: fake, handle: handle, frame: unconfirmed, splitAt: splitAt, now: fixedNow)

        #expect(out.beforeCount == 3, "three past-event drawers should be in before-window")
        #expect(out.afterCount == 3, "three future-event drawers should be in after-window")
        // Laplace smoothing reduces JS for a 3-vs-3 disjoint split over a
        // 2-bin vocabulary to ~0.457; a threshold of 0.3 is meaningfully
        // high while robust to the smoothing.
        #expect(out.drift.jensenShannon > 0.3, "full room shift between windows should be high drift")
    }

    // CK-DR-5: partial-overlap vocabulary (before = {study, work},
    // after = {work, lab}). Without Laplace smoothing the absent bin
    // produces a degenerate distribution that lets KL go negative.
    // With smoothing KL ≥ 0 is guaranteed (Gibbs' inequality).
    @Test("partial-overlap vocabulary gives non-negative KL divergence")
    func partialOverlapKLNonNegative() async throws {
        let handle = makeTestHandle()

        // Before-window: two rooms.
        let pastEvent = fixedNow.addingTimeInterval(-7_200)
        // After-window: overlaps on "work" but adds "lab", drops "study".
        let futureEvent = fixedNow.addingTimeInterval(7_200)
        let drawers = [
            makeTestDrawer(parentNodeId: "study", filedAt: fixedNow, eventTime: pastEvent),
            makeTestDrawer(parentNodeId: "work", filedAt: fixedNow, eventTime: pastEvent),
            makeTestDrawer(parentNodeId: "work", filedAt: fixedNow, eventTime: futureEvent),
            makeTestDrawer(parentNodeId: "lab", filedAt: fixedNow, eventTime: futureEvent),
        ]
        let fake = RecipeEstateReadsFake(recallFrame: { _, _ in drawers })

        let splitAt = fixedNow
        let out = try await Drift.run(
            reads: fake, handle: handle, frame: unconfirmed, splitAt: splitAt, now: fixedNow)

        // KL must be ≥ 0 (Gibbs' inequality). A negative value indicates
        // the histogram builder constructed distributions that violate the
        // valid-distribution invariant (partial support, no smoothing).
        #expect(out.drift.klDivergence >= 0,
                "KL divergence must be non-negative; got \(out.drift.klDivergence)")
        #expect(out.drift.jensenShannon >= 0,
                "Jensen-Shannon must be non-negative; got \(out.drift.jensenShannon)")
    }
}
