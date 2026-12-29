import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import PersistenceKit
import PersistenceKitInMemory
@testable import CognitionKit
import CognitionKitTestSupport

/// ThemeWeather — topic lens (category 2, SPEC § 4.2). Recall a set,
/// and for each room compare its historical presence (raw count) to its
/// recent attention (decay-weighted mass by capture time) via NeuronKit
/// `themeWeather` — momentum, not just presence. Read-only. Swift peer
/// of run_theme_weather.
///
/// These fixtures give every capture the same fixed instant. The
/// heating/cooling direction is asserted in NeuronKit's
/// ThemeWeatherLensTests over synthetic categories with uneven recent mass.
/// These tests assert the recipe's own sequencing layer: room
/// bucketing, the equal-recency wash (uniform capture time ⇒ recent
/// share ≈ historical share ⇒ momentum ≈ 0), deterministic ordering,
/// and the empty guard.
@Suite("ThemeWeatherTests")
struct ThemeWeatherTests {

    /// Shared capture and window anchor keeps temporal comparisons independent of the wall clock.
    private let fixedNow = Date(timeIntervalSince1970: 1_700_000_000)

    private var unconfirmed: LocusKit.RecallFrame {
        LocusKit.RecallFrame(filterChain: [.unconfirmed])
    }

    // CK-TW-A: every populated room reports a momentum; drawers captured
    // together (equal recency) give every room a recent share equal to
    // its historical share, so all momenta wash to ≈ 0 — presence alone
    // is not momentum.
    @Test("uniform capture time washes momentum to zero per room")
    func uniformCaptureTimeWashesMomentum() async throws {
        let handle = makeTestHandle()
        let alphaDrawer = makeTestDrawer(parentNodeId: "alpha", filedAt: fixedNow)
        let betaDrawer = makeTestDrawer(parentNodeId: "beta", filedAt: fixedNow)
        let drawers = [alphaDrawer, makeTestDrawer(parentNodeId: "alpha", filedAt: fixedNow),
                       makeTestDrawer(parentNodeId: "alpha", filedAt: fixedNow), betaDrawer]
        let fake = RecipeEstateReadsFake(recallFrame: { _, _ in drawers })

        let weather = try await ThemeWeather.run(
            reads: fake, handle: handle, frame: unconfirmed,
            halfLifeSeconds: 1_000_000_000, now: fixedNow)

        #expect(Set(weather.map(\.category)) == Set([alphaDrawer.parentNodeId, betaDrawer.parentNodeId]),
                "each populated room reports a momentum")
        for momentum in weather {
            #expect(abs(momentum.momentum) < 1e-6,
                    "equal recency ⇒ no momentum for \(momentum.category)")
        }
    }

    // Hottest-first ordering and the exact-tie name tie-break are asserted
    // in NeuronKit's ThemeWeatherLensTests over synthetic categories. This
    // fixture constructs equal capture times to isolate the equal-recency wash.

    // CK-TW-2: an empty estate yields no momentum (guarded).
    @Test("empty estate is guarded")
    func emptyEstateIsGuarded() async throws {
        let handle = makeTestHandle()
        let fake = RecipeEstateReadsFake(recallFrame: { _, _ in [] })

        let weather = try await ThemeWeather.run(
            reads: fake, handle: handle, frame: unconfirmed,
            halfLifeSeconds: 2_000, now: fixedNow)

        #expect(weather.isEmpty)
    }

    // CK-TW-C: the result is a deterministic function of estate + now —
    // the same inputs rank identically on every run.
    @Test("result is deterministic for a fixed now")
    func resultIsDeterministicForFixedNow() async throws {
        let handle = makeTestHandle()
        let drawers = ["a", "b", "a"].map { makeTestDrawer(parentNodeId: $0, filedAt: fixedNow) }
        let fake = RecipeEstateReadsFake(recallFrame: { _, _ in drawers })
        let now = fixedNow.addingTimeInterval(60)

        let first = try await ThemeWeather.run(
            reads: fake, handle: handle, frame: unconfirmed,
            halfLifeSeconds: 2_000, now: now)
        let second = try await ThemeWeather.run(
            reads: fake, handle: handle, frame: unconfirmed,
            halfLifeSeconds: 2_000, now: now)

        #expect(first == second)
    }
}
