import Testing
import SubstrateTypes
import Foundation
@testable import LocusKit
// DO NOT REIMPLEMENT SUBSTRATE MATH: the primitives are conformance-gated across ports,
// so a local copy drifts. See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
import SubstrateLib

extension EvaluatorTests {

    // MARK: - Default filter insertion (§ 7.9.5)

    @Test("Default insertion: unconfirmed drawer included by ordinary recall")
    func defaults_includeUnconfirmed() async throws {
        let estate = try await makeEstate()
        _ = try await estate.capture(frame(room: "r1"), now: Date(timeIntervalSince1970: 1_700_000_000))  // provenance stays at 0
        let stream = await estate.recall(
            RecallFrame(filterChain: [.inRoom("r1")]),
            now: TestInstant.now
        )
        let rows = await drain(stream)
        #expect(rows.count == 1)
    }

    @Test("Default insertion: confirmed drawer included")
    func defaults_includeConfirmed() async throws {
        let estate = try await makeEstate()
        _ = try await captureAndConfirm(frame(room: "r1"), into: estate)
        let stream = await estate.recall(
            RecallFrame(filterChain: [.inRoom("r1")]),
            now: TestInstant.now
        )
        let rows = await drain(stream)
        #expect(rows.count == 1)
    }

    @Test("Explicit .userConfirmed filter excludes unconfirmed drawer")
    func userConfirmed_excludesUnconfirmed() async throws {
        let estate = try await makeEstate()
        _ = try await estate.capture(frame(room: "r1"), now: Date(timeIntervalSince1970: 1_700_000_000))  // provenance stays at 0
        let stream = await estate.recall(
            RecallFrame(filterChain: [.inRoom("r1"), .userConfirmed]),
            now: TestInstant.now
        )
        let rows = await drain(stream)
        #expect(rows.isEmpty)
    }
}
