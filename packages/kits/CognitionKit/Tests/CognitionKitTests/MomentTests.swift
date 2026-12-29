import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateML
import SubstrateTypes
@testable import CognitionKit
import CognitionKitTestSupport

/// MomentTests — temporal fingerprint signature recipe (Lens 1, Time).
/// Verifies the recipe result equals the lens result on the same shaped
/// input (C-3), and the degenerate empty-estate path is guarded (B-8).
@Suite("MomentTests")
struct MomentTests {

    /// Shared capture and window anchor keeps temporal comparisons independent of the wall clock.
    private let fixedNow = Date(timeIntervalSince1970: 1_700_000_000)

    // CK-MO-1: recipe result equals the lens result on the same shaped input.
    @Test("recipe result matches direct lens call on same shaped input")
    func recipeResultMatchesDirectLensCall() async throws {
        let handle = makeTestHandle()
        let now = fixedNow
        let primaryWindow = fixedNow.addingTimeInterval(-3600)...fixedNow.addingTimeInterval(-1800)
        let cmpWindow = fixedNow.addingTimeInterval(-1800)...now
        let primaryFPs: [Fingerprint256] = [8, 9, 10].map { Fingerprint256.zero.with(bit: $0) }
        let cmpFPs: [Fingerprint256] = (0..<5).map { Fingerprint256.zero.with(bit: $0) }
        let fake = RecipeEstateReadsFake()
        await fake.scriptGlkFingerprintsCaptured { _, window in
            if window == primaryWindow { return primaryFPs }
            if window == cmpWindow { return cmpFPs }
            throw FakeUnscripted(verb: "glkFingerprintsCaptured window")
        }

        // Shape input identically to Moment.run.
        let primaryRows = primaryFPs.map { RowLite(fingerprint: $0, captureHLC: .zero) }
        let candidates: [Fingerprint256] = cmpFPs.isEmpty
            ? [] : [MomentSummary.orReduce(cmpFPs)]
        let expected = NeuronKit.momentSignature(
            fingerprints: primaryRows, candidates: candidates)

        // Run the recipe.
        let out = try await Moment.run(
            reads: fake, handle: handle,
            window: primaryWindow,
            comparisonWindows: [cmpWindow],
            now: now)

        #expect(out.windowCount == primaryFPs.count)
        #expect(out.result == expected,
                "recipe result must equal the direct lens call on the same shaped input")
        #expect(out.comparisonCounts == [cmpFPs.count])
    }

    // CK-MO-2: empty primary window yields zero signature and empty ranking
    // (B-8 total-over-edge-input posture).
    @Test("empty primary window is guarded")
    func emptyPrimaryWindowIsGuarded() async throws {
        let handle = makeTestHandle()
        let fake = RecipeEstateReadsFake()
        await fake.scriptGlkFingerprintsCaptured { _, _ in [] }
        let now = fixedNow
        // Past window that precedes any captures.
        let emptyWindow = fixedNow.addingTimeInterval(-7200)...fixedNow.addingTimeInterval(-3600)
        let out = try await Moment.run(
            reads: fake, handle: handle,
            window: emptyWindow,
            comparisonWindows: [],
            now: now)

        #expect(out.windowCount == 0)
        #expect(out.result.signature == .zero)
        #expect(out.result.ranking.isEmpty)
        #expect(out.comparisonCounts.isEmpty)
    }

    // CK-MO-3: the primary window has one fingerprint and the comparison
    // list is empty, so there is no candidate and the ranking is empty.
    @Test("non-empty primary, no comparisons: signature present, ranking empty")
    func noComparisonWindowsYieldsEmptyRanking() async throws {
        let handle = makeTestHandle()
        let now = fixedNow
        let window = fixedNow.addingTimeInterval(-3600)...now
        let fake = RecipeEstateReadsFake()
        await fake.scriptGlkFingerprintsCaptured { _, requested in
            requested == window ? [.zero.with(bit: 0)] : []
        }

        let out = try await Moment.run(
            reads: fake, handle: handle,
            window: window,
            comparisonWindows: [],
            now: now)

        #expect(out.windowCount == 1)
        #expect(out.result.ranking.isEmpty, "no candidates → no ranking")
        #expect(out.comparisonCounts.isEmpty)
    }
}
