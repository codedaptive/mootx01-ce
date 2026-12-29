import Foundation
import SubstrateML
import Testing

private struct PPMIFixtureExpected {
    let source: String
    let context: String
    let score: Double
}

@Suite("PPMI shared numerical contract")
struct PPMIConformanceTests {
    private func fixture() throws -> (PPMIRequest, [PPMIFixtureExpected]) {
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
            .deletingLastPathComponent().appendingPathComponent("SharedVectors/ppmi_hand_computed.tsv")
        let text = try String(contentsOf: url, encoding: .utf8)
        var alpha = 0.75
        var keep = 32
        var workLimit = 1_000_000
        var pairs: [DirectedPairCount] = []
        var expected: [PPMIFixtureExpected] = []
        for line in text.split(whereSeparator: \.isNewline) {
            let fields = line.split(separator: "|", omittingEmptySubsequences: false).map(String.init)
            guard let kind = fields.first, !kind.hasPrefix("#") else { continue }
            switch kind {
            case "alpha": alpha = try #require(Double(fields[1]))
            case "keep": keep = try #require(Int(fields[1]))
            case "workLimit": workLimit = try #require(Int(fields[1]))
            case "pair":
                pairs.append(DirectedPairCount(sourceTermID: fields[1], contextTermID: fields[2],
                    count: try #require(UInt64(fields[3]))))
            case "expected":
                expected.append(PPMIFixtureExpected(source: fields[1], context: fields[2],
                    score: try #require(Double(fields[3]))))
            default: Issue.record("unknown PPMI fixture row: \(line)")
            }
        }
        return (PPMIRequest(counts: pairs, keep: keep, alpha: alpha, workLimit: workLimit), expected)
    }

    @Test func handComputedDirectedSmoothedMatrixMatchesSharedFixture() throws {
        let (request, expected) = try fixture()
        let result = try PPMI.neighbours(request: request)
        #expect(result.completed)
        #expect(result.reason == nil)
        #expect(result.consumedWork == 10)
        #expect(result.neighbours["term-a"]?.map(\.termID) == ["ctx-a", "ctx-b"])
        #expect(result.neighbours["term-x"]?.map(\.termID) == ["ctx-d"])
        #expect(result.neighbours["term-empty"] == nil)
        #expect(result.neighbours["term-a"]?.contains(where: { $0.termID == "ctx-zero" }) == false)
        for row in expected {
            let actual = try #require(result.neighbours[row.source]?.first(where: { $0.termID == row.context }))
            #expect(abs(actual.score - row.score) < 1e-12)
        }
    }

    @Test func boundedWorkReturnsNoPartialNeighborSet() throws {
        let (request, _) = try fixture()
        let bounded = PPMIRequest(counts: request.counts, keep: request.keep,
            alpha: request.alpha, workLimit: 3)
        let result = try PPMI.neighbours(request: bounded)
        #expect(!result.completed)
        #expect(result.reason == "workLimit")
        #expect(result.neighbours.isEmpty)
        #expect(result.consumedWork == 3)
    }

    @Test func payloadEncodingRoundsHalfAwayAndClampsToNonnegativeInt16() throws {
        #expect(try PPMI.encode(score: 0.0005) == 1)
        #expect(try PPMI.encode(score: 1.2345) == 1_235)
        #expect(try PPMI.encode(score: 100) == Int16.max)
        #expect(throws: (any Error).self) { try PPMI.encode(score: -0.001) }
        #expect(throws: (any Error).self) { try PPMI.encode(score: .infinity) }
    }
}
