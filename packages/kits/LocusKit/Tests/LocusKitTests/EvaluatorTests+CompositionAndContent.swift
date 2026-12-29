import Testing
import SubstrateTypes
import Foundation
@testable import LocusKit
// DO NOT REIMPLEMENT SUBSTRATE MATH: the primitives are conformance-gated across ports,
// so a local copy drifts. See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
import SubstrateLib

extension EvaluatorTests {

    // MARK: - Composition (.all / .not)

    @Test(".all + .not composes — currentlyBelieve AND NOT trustworthy")
    func composition_allWithNot() async throws {
        let estate = try await makeEstate()
        let dTrustworthy = try await captureAndConfirm(
            frame(content: "trustworthy"), into: estate
        )
        let dDerived = try await captureAndConfirm(
            frame(content: "derived"), into: estate
        )
        // Flip the second drawer's trust to .derived (above threshold).
        try await estate._setAdjective(rowID: dDerived.id, newAdjective: 0x100000)
        let stream = await estate.recall(
            RecallFrame(filterChain: [
                .all([.currentlyBelieve, .not(.trustworthy)]),
                .userConfirmed
            ]),
            now: TestInstant.now
        )
        let rows = await drain(stream)
        #expect(rows.count == 1)
        #expect(rows.first?.id == dDerived.id)
        #expect(rows.first?.id != dTrustworthy.id)
    }

    // MARK: - Content-tier filter (§ 7.9.4 step 4)

    @Test(".contentMatches substring filter")
    func contentMatches_filtersBySubstring() async throws {
        let estate = try await makeEstate()
        _ = try await captureAndConfirm(frame(content: "hello world"), into: estate)
        _ = try await captureAndConfirm(frame(content: "goodbye moon"), into: estate)
        let stream = await estate.recall(
            RecallFrame(filterChain: [.contentMatches("hello")]),
            now: TestInstant.now
        )
        let rows = await drain(stream)
        #expect(rows.count == 1)
        #expect(rows.first?.content == "hello world")
    }
}
