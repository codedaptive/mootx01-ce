import SynapseKit
import Testing
@testable import GeniusLocusKit

extension SpanEncodeDutyTests {
    enum ChunkAction: Sendable {
        case none, enter(Int), erase(Int, String), fail(Int)
    }

    actor ChunkWriter: SpanVectorWriter {
        struct BatchFailure: Error {}
        let action: ChunkAction
        let gate: ForegroundGate
        let context: FakeContext
        private(set) var events: [String] = []
        private(set) var batches: [[String]] = []
        private(set) var written: [String] = []

        init(_ action: ChunkAction, gate: ForegroundGate, context: FakeContext) {
            self.action = action
            self.gate = gate
            self.context = context
        }

        func beginBatch() async throws { events.append("begin") }
        func endBatch() async throws { events.append("end") }

        func writeSpanVectors(itemID: String, modelID: String, modelVersion: String, spans: [SpanVectorInput]) async throws {
            Issue.record("Expected the batch overload even for a single drawer")
        }

        func writeSpanVectors(_ writes: [SpanVectorWrite]) async throws {
            events.append("write")
            let ids = writes.map(\.itemID)
            batches.append(ids)
            switch action {
            case .enter(let call) where call == batches.count: gate.enter()
            case .erase(let call, let id) where call == batches.count: await context.eraseAfterSnapshot(id)
            case .fail(let call) where call == batches.count: throw BatchFailure()
            default: break
            }
            written += ids
        }
    }

    typealias ChunkRow = (name: String, action: ChunkAction, sizes: [Int], encoded: Int,
                          skipped: Int, gaveWay: Bool, paid: [Range<Int>])
    static let chunkRows: [ChunkRow] = [
        ("no gate", .none, [8, 8, 4], 20, 0, false, [0..<20]),
        ("gate entered during chunk 1", .enter(1), [8], 8, 0, true, [0..<8]),
        ("gate entered during chunk 2", .enter(2), [8, 8], 16, 0, true, [0..<16]),
        ("drawer-10 erased during chunk 1", .erase(1, "drawer-10"), [8, 7, 4], 19, 1, false, [0..<10, 11..<20]),
        ("chunk 2 batch write throws", .fail(2), [8, 8, 1, 1, 1, 1, 1, 1, 1, 1, 4], 20, 0, false, [0..<20]),
    ]

    @Test(arguments: chunkRows)
    func batchWritesInChunks(row: ChunkRow) async throws {
        let gate = ForegroundGate()
        let ids = (0..<20).map { "drawer-\($0)" }
        let context = FakeContext(items: ids.map { (id: $0, content: "short text") })
        let writer = ChunkWriter(row.action, gate: gate, context: context)
        let result = try await SpanEncodeDuty._encodeBatch(
            context: context, encoder: FakeEncoder(), writer: writer, limit: 64, gate: gate, now: t0)

        let paid = row.paid.flatMap { ids[$0] }
        let batches = await writer.batches
        try #require(batches.map(\.count) == row.sizes)
        if case .fail = row.action {
            #expect(batches[1] == Array(ids[8..<16]))
        }
        #expect(await writer.events == ["begin"] + Array(repeating: "write", count: row.sizes.count) + ["end"])
        #expect(await writer.written == paid)
        let entries = await context.entries
        #expect(entries.filter(\.indexed).map(\.id) == paid)
        #expect(result.encodedSourceIDs == paid)
        #expect(result.encoded == row.encoded)
        #expect(result.skipped == row.skipped)
        #expect(result.failed == 0)
        #expect(result.gaveWay == row.gaveWay)
    }
}
