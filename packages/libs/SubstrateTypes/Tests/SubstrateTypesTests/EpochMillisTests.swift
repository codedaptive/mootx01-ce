// EpochMillisTests.swift
//
// The Date-to-milliseconds rule against the shared fixture
// Tests/Conformance/epoch_millis_rounding.json. Every caller instant is built
// the way the ARIA boundary builds it (`Date(timeIntervalSince1970: ms / 1000)`)
// and must narrow back to its exact millisecond; every sub-millisecond seconds
// value must narrow to the nearest millisecond. Rust twins: substrate_types
// `epoch_millis::tests` (whole_millisecond_instants_round_trip,
// sub_millisecond_instants_round_to_nearest, non_finite_and_out_of_range_clamp)
// and, over the full fixture, aria-mcp knowledge_journal
// `epoch_millis_rounding_fixture`.

import Foundation
import Testing
@testable import SubstrateTypes

@Suite("EpochMillis rounding")
struct EpochMillisTests {

    private struct Case: Decodable {
        let label: String
        let millis: Int64
        let text: String?
        let seconds: Double?
        let swiftTruncationDiffers: Bool
    }

    private struct Fixture: Decodable {
        let cases: [Case]
        let secondsCases: [Case]
    }

    private func fixture() throws -> Fixture {
        let url = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .appendingPathComponent("../Conformance/epoch_millis_rounding.json")
            .standardizedFileURL
        return try JSONDecoder().decode(Fixture.self, from: Data(contentsOf: url))
    }

    @Test("every fixture instant narrows to its millisecond")
    func fixtureInstants() throws {
        let cases = try fixture().cases
        #expect(cases.count >= 50)
        for entry in cases {
            let date = Date(timeIntervalSince1970: Double(entry.millis) / 1000)
            #expect(EpochMillis.from(date) == entry.millis, "\(entry.label): \(entry.text ?? "")")
        }
    }

    @Test("sub-millisecond instants round to the nearest millisecond")
    func subMillisecondInstants() throws {
        let cases = try fixture().secondsCases
        #expect(cases.count >= 6)
        for entry in cases {
            let date = Date(timeIntervalSince1970: entry.seconds ?? .nan)
            #expect(EpochMillis.from(date) == entry.millis, "\(entry.label)")
        }
    }

    /// The fixture discriminates: its truncation flags hold in this port's
    /// arithmetic, so a truncating narrowing (`Int64(t * 1000)`) would miss
    /// every flagged case. The truncation is computed here, in the test, as
    /// the oracle for the flag; product code never narrows that way.
    @Test("the fixture's Swift truncation flags hold, and enough cases are flagged")
    func truncationFlagsHold() throws {
        let fixture = try fixture()
        var flagged = 0
        for entry in fixture.cases + fixture.secondsCases {
            let date = entry.seconds.map { Date(timeIntervalSince1970: $0) }
                ?? Date(timeIntervalSince1970: Double(entry.millis) / 1000)
            let truncated = Int64(date.timeIntervalSince1970 * 1000)
            #expect((truncated != entry.millis) == entry.swiftTruncationDiffers, "\(entry.label)")
            if entry.swiftTruncationDiffers { flagged += 1 }
        }
        #expect(flagged >= 20)
    }

    @Test("a non-finite or out-of-range instant clamps instead of trapping")
    func clamps() {
        #expect(EpochMillis.from(Date(timeIntervalSince1970: .nan)) == 0)
        #expect(EpochMillis.from(Date(timeIntervalSince1970: .infinity)) == .max)
        #expect(EpochMillis.from(Date(timeIntervalSince1970: -.infinity)) == .min)
        #expect(EpochMillis.from(Date(timeIntervalSince1970: 1e17)) == .max)
        #expect(EpochMillis.from(Date(timeIntervalSince1970: -1e17)) == .min)
        #expect(EpochMillis.from(.distantFuture) == 64_092_211_200_000)
    }
}
