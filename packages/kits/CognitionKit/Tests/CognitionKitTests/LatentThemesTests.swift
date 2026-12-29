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
private let latentThemesCaptureNow = Date(timeIntervalSince1970: 1_800_000_000)

/// LatentThemesLens — topic lens (category 2, SPEC § 4.2). Recalls a
/// set of drawers, builds the co-occurrence of their metadata
/// field-value labels (`room:` / `kind:` / `channel:` / `sensitivity:`,
/// spelled as the Swift case names — the canonical label vocabulary
/// both versions emit), and factors it into soft latent themes — the
/// emergent topics in how the estate is filed, with mixed membership.
/// Read-only; deterministic for the lens's fixed seed. Swift peer of
/// run_latent_themes.
@Suite("LatentThemesTests")
struct LatentThemesTests {

    /// Admit elevated rows too — recall defaults to a normal sensitivity
    /// ceiling, which would otherwise drop the elevated work regime.
    private var allRows: LocusKit.RecallFrame {
        LocusKit.RecallFrame(filterChain: [
            .unconfirmed, .sensitivityAtMost(.secret),
        ])
    }

    private func dominant(_ themes: LatentThemes, _ label: String) throws -> Int {
        try #require(themes.loadings.first { $0.label == label }).dominantTheme
    }

    // CK-LT-1: two FULLY DISJOINT metadata regimes across the recalled
    // set — study drawers (room:study, prose, typed, normal) vs work
    // drawers (room:work, code, voiced, elevated), sharing no
    // field-value — separate into two latent themes. (Shared
    // field-values would correctly LINK the regimes; disjoint ones make
    // the separation clean.)
    @Test("two disjoint filing regimes separate into two themes")
    func twoRegimesSeparateIntoThemes() async throws {
        let handle = makeTestHandle()
        let studyNodeId = "study", workNodeId = "work"
        let drawers = (0..<3).map { _ in
            makeTestDrawer(parentNodeId: studyNodeId, filedAt: latentThemesCaptureNow)
        } + (0..<3).map { _ in
            // Capture stores code/voiced in operational bits and elevated in adjective bits.
            makeTestDrawer(parentNodeId: workNodeId, filedAt: latentThemesCaptureNow,
                           adjectiveBitmap: 1024, operationalBitmap: 65)
        }
        let fake = RecipeEstateReadsFake(recallFrame: { _, _ in drawers })

        let themes = try await LatentThemesLens.run(
            reads: fake, handle: handle, frame: allRows, k: 2, now: latentThemesCaptureNow)
        #expect((await fake.calls).filter { $0.hasPrefix("recall(frame)") && $0.hasSuffix(" now: 1800000000.0") }.count == 1,
                "every recall runs at the caller's instant")

        #expect(themes.k == 2)
        // The study/prose field-values cluster together, distinct from work/code.
        let study = try dominant(themes, "room:\(studyNodeId)")
        #expect(try dominant(themes, "kind:prose") == study, "study & prose share a theme")
        let work = try dominant(themes, "room:\(workNodeId)")
        #expect(try dominant(themes, "kind:code") == work, "work & code share a theme")
        #expect(study != work, "the two filing regimes are different latent themes")
    }

    // CK-LT-2: an empty estate yields no themes — guarded.
    @Test("empty estate has no themes")
    func emptyEstateHasNoThemes() async throws {
        let handle = makeTestHandle()
        let fake = RecipeEstateReadsFake(recallFrame: { _, _ in [] })

        let themes = try await LatentThemesLens.run(
            reads: fake, handle: handle, frame: allRows, k: 2, now: latentThemesCaptureNow)

        #expect(themes.loadings.isEmpty)
    }
}
