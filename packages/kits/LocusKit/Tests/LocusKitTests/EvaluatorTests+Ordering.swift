import Testing
import SubstrateTypes
import Foundation
@testable import LocusKit
// DO NOT REIMPLEMENT SUBSTRATE MATH: the primitives are conformance-gated across ports,
// so a local copy drifts. See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
import SubstrateLib

extension EvaluatorTests {

    // MARK: - Ordering

    @Test(".byEventTimeDesc orders newest first")
    func ordering_desc() async throws {
        let estate = try await makeEstate()
        let d1 = try await captureAndConfirm(frame(content: "a"), into: estate)
        let d2 = try await captureAndConfirm(frame(content: "b"), into: estate, now: d1.filedAt.addingTimeInterval(1))
        let d3 = try await captureAndConfirm(frame(content: "c"), into: estate, now: d2.filedAt.addingTimeInterval(1))
        let stream = await estate.recall(
            RecallFrame(filterChain: [.currentlyBelieve, .userConfirmed],
                        ordering: .byEventTimeDesc),
            now: TestInstant.now
        )
        let rows = await drain(stream)
        #expect(rows.map(\.id) == [d3.id, d2.id, d1.id])
    }

    @Test(".byEventTimeAsc orders oldest first")
    func ordering_asc() async throws {
        let estate = try await makeEstate()
        let d1 = try await captureAndConfirm(frame(content: "a"), into: estate)
        let d2 = try await captureAndConfirm(frame(content: "b"), into: estate, now: d1.filedAt.addingTimeInterval(1))
        let d3 = try await captureAndConfirm(frame(content: "c"), into: estate, now: d2.filedAt.addingTimeInterval(1))
        let stream = await estate.recall(
            RecallFrame(filterChain: [.currentlyBelieve, .userConfirmed],
                        ordering: .byEventTimeAsc),
            now: TestInstant.now
        )
        let rows = await drain(stream)
        #expect(rows.map(\.id) == [d1.id, d2.id, d3.id])
    }

    // MARK: - § 7.9.7 worked example integration test

    @Test("§ 7.9.7 worked example: family/connie room with default trust+state filters")
    func workedExample_familyConnie() async throws {
        let estate = try await makeEstate()
        for i in 0..<5 {
            _ = try await captureAndConfirm(
                frame(content: "fc-\(i)", room: "family/connie"), into: estate,
                now: Date(timeIntervalSince1970: 1_700_000_000 + Double(i))
            )
        }
        for i in 0..<2 {
            _ = try await captureAndConfirm(
                frame(content: "other-\(i)", room: "other-room"), into: estate,
                now: Date(timeIntervalSince1970: 1_700_000_005 + Double(i))
            )
        }
        let stream = await estate.recall(
            RecallFrame(filterChain: [
                .inRoom("family/connie"),
                .currentlyBelieve,
                .trustworthy
            ],
                        limit: 50,
                        ordering: .byEventTimeDesc),
            now: TestInstant.now
        )
        let rows = await drain(stream)
        #expect(rows.count == 5)
        // The room filter is applied in the predicate; the result struct has no room field.
        // Descending by filedAt
        let sorted = rows.sorted { $0.filedAt > $1.filedAt }
        #expect(rows.map(\.id) == sorted.map(\.id))
    }
}
