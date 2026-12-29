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
private let anticipateCaptureNow = Date(timeIntervalSince1970: 1_800_000_000)

/// Anticipate — prediction lens (category 8, SPEC § 4.2). Learn, from
/// the estate's own memories, which capture actions reach a target
/// outcome: each drawer is an (action = capture channel, outcome =
/// content kind, success = user-confirmed) observation fed to NeuronKit
/// `anticipate`. "To reach Y, you tend to do X." The recipe owns the
/// confirmation axis: it unions a confirmed recall (success) and an
/// unconfirmed recall (non-success) under the caller's scope. Read-only,
/// with scripted estate reads. Swift peer of run_anticipate.
@Suite("AnticipateTests")
struct AnticipateTests {

    private func reads(confirmed: [Drawer], unconfirmed: [Drawer]) -> RecipeEstateReadsFake {
        RecipeEstateReadsFake(recallFrame: { _, frame in
            guard frame.filterChain.count == 1 else { return [] }
            switch frame.filterChain[0] {
            case .userConfirmed: return confirmed
            case .unconfirmed: return unconfirmed
            default: return []
            }
        })
    }

    private var scope: LocusKit.RecallFrame {
        LocusKit.RecallFrame(filterChain: [.unconfirmed])
    }

    // CK-AC-1: the action→outcome mapping runs on scripted reads — the channel
    // for code-kind memories surfaces as the action for that
    // outcome, and a channel that only produced prose does not.
    @Test("action→outcome mapping flows end-to-end")
    func actionOutcomeMappingFlows() async throws {
        let handle = makeTestHandle()
        let drawers = (0..<3).map { _ in makeTestDrawer(filedAt: anticipateCaptureNow, operationalBitmap: 64) }
            + (0..<2).map { _ in makeTestDrawer(filedAt: anticipateCaptureNow, operationalBitmap: 1) }
        let fake = reads(confirmed: [], unconfirmed: drawers)

        let predictions = try await Anticipate.run(
            reads: fake, handle: handle, frame: scope,
            targetOutcome: UInt8(ContentKind.code.rawValue), k: 5, minObservations: 1, now: anticipateCaptureNow)
        #expect((await fake.calls).filter { $0.hasPrefix("recall(frame)") && $0.hasSuffix(" now: 1800000000.0") }.count == 2,
                "every recall runs at the caller's instant")

        let typed = UInt8(CaptureChannel.typed.rawValue)
        let voiced = UInt8(CaptureChannel.voiced.rawValue)
        #expect(predictions.contains { $0.action == typed },
                "typed captures produced the code outcome")
        #expect(!predictions.contains { $0.action == voiced },
                "voiced led to prose, not code")
    }

    // CK-AC-2: an outcome never produced yields no predictions (guarded).
    @Test("unseen outcome yields no predictions")
    func unseenOutcomeIsEmpty() async throws {
        let handle = makeTestHandle()
        let fake = reads(confirmed: [], unconfirmed: [makeTestDrawer(filedAt: anticipateCaptureNow, operationalBitmap: 64)])

        let predictions = try await Anticipate.run(
            reads: fake, handle: handle, frame: scope,
            targetOutcome: UInt8(ContentKind.fingerprintOnly.rawValue),
            k: 5, minObservations: 1, now: anticipateCaptureNow)

        #expect(predictions.isEmpty)
    }

    // CK-AC-3: success DIFFERENTIATION from confirmed and unconfirmed rows.
    // Two channels both reach the code outcome, but typed captures
    // get confirmed (succeed) far more often than voiced ones — so for
    // "reach code," typed ranks above voiced with a higher learned
    // success rate.
    @Test("confirmation differentiates success rates")
    func confirmationDifferentiatesSuccess() async throws {
        let handle = makeTestHandle()
        // Confirmation occupies provenance bits 18–23; channel and kind are operational.
        let confirmed = (0..<3).map { _ in
            makeTestDrawer(filedAt: anticipateCaptureNow, provenance: 262144, operationalBitmap: 64)
        } + [makeTestDrawer(filedAt: anticipateCaptureNow, provenance: 262144, operationalBitmap: 65)]
        let unconfirmed = [makeTestDrawer(filedAt: anticipateCaptureNow, operationalBitmap: 64)]
            + (0..<3).map { _ in makeTestDrawer(filedAt: anticipateCaptureNow, operationalBitmap: 65) }
        let fake = reads(confirmed: confirmed, unconfirmed: unconfirmed)

        let predictions = try await Anticipate.run(
            reads: fake, handle: handle, frame: scope,
            targetOutcome: UInt8(ContentKind.code.rawValue), k: 5, minObservations: 1, now: anticipateCaptureNow)

        let typed = UInt8(CaptureChannel.typed.rawValue)
        let voiced = UInt8(CaptureChannel.voiced.rawValue)
        #expect(predictions.first?.action == typed,
                "the more-confirmed action leads for the code outcome")
        let typedPrediction = try #require(predictions.first { $0.action == typed })
        let voicedPrediction = try #require(predictions.first { $0.action == voiced })
        #expect(typedPrediction.successRate > voicedPrediction.successRate,
                "typed's learned success rate exceeds voiced's")
        // Both action→outcome cells saw all four observations (confirmed
        // + unconfirmed unioned), so the rate is differentiation, not
        // coverage.
        #expect(typedPrediction.count == 4)
        #expect(voicedPrediction.count == 4)
    }

    // Security invariant: the recipe deliberately
    // owns the confirmation axis (dual confirmed/unconfirmed recall computes a
    // differentiated success rate — unconfirmed rows are the non-success
    // signal, not a leak). But `withoutConfirmationLevel` must strip ONLY the
    // confirmation-level filters — the caller's real access gate,
    // `.sensitivityAtMost`, and every other scoping filter must survive so the
    // two recalls stay bounded by the caller's clearance. This test locks it.
    @Test("withoutConfirmationLevel preserves sensitivity and other filters")
    func withoutConfirmationLevelPreservesSensitivity() {
        let chain: [Filter] = [
            .userConfirmed,
            .sensitivityAtMost(.elevated),
            .unconfirmed,
            .inWing("study"),
            .automatedConfirmedOnly,
        ]
        let base = Anticipate.withoutConfirmationLevel(chain)
        // The input chain carries three confirmation-level filters; the base
        // must drop all of them.
        #expect(!base.contains {
            switch $0 {
            case .userConfirmed, .automatedConfirmedOnly, .unconfirmed: return true
            default: return false
            }
        })
        // The access gate and other scoping filters survive.
        #expect(base.contains {
            if case .sensitivityAtMost(.elevated) = $0 { return true }
            return false
        }, "the caller's sensitivity ceiling must NOT be stripped alongside confirmation")
        #expect(base.contains {
            if case .inWing(let w) = $0 { return w == "study" }
            return false
        }, "wing scoping must survive the confirmation strip")
    }
}
