// SpanEncodeDutyTests+Batching.swift
// SpanEncodeDutyTests: batch encoding, batch publication and the fake-encoder pump (suite declared in SpanEncodeDutyTests.swift).

import Testing
import Foundation
import CorpusKit
import SynapseKit
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

extension SpanEncodeDutyTests {
    @Test("ADR-028 E1: one encoder call covers every pending drawer in the batch")
    func batchEncodesWithOneEncoderCall() async throws {
        let context = FakeContext(items: fiveItems())
        let writer = FakeWriter()
        let encoder = CountingEncoder()

        let result = try await SpanEncodeDuty._encodeBatch(
            context: context, encoder: encoder, writer: writer, limit: 64, now: t0)

        #expect(result.encoded == 5)
        #expect(result.failed == 0)
        #expect(encoder.calls == 1, "the batch is one round trip through the encoder")
        #expect(await writer.callCount() == 5, "the vectors are dealt back to every drawer")
    }

    @Test("ADR-028 E1: a failed batch falls back per drawer and only the bad drawer fails")
    func batchFailureFallsBackPerDrawer() async throws {
        var items = fiveItems()
        items[2] = (id: "drawer-2", content: "this drawer holds poison words for the encoder")
        let context = FakeContext(items: items)
        let writer = FakeWriter()
        let encoder = CountingEncoder()

        let result = try await SpanEncodeDuty._encodeBatch(
            context: context, encoder: encoder, writer: writer, limit: 64, now: t0)

        #expect(result.encoded == 4, "the four clean drawers are encoded on their own")
        #expect(result.failed == 1, "the poisoned drawer alone fails")
        #expect(encoder.calls == 6, "one batch call, then one call per drawer")
        #expect(await context.isIndexed("drawer-2") == false, "bit 27 stays clear for retry")
        #expect(await writer.spanCount(for: "drawer-2") == 0)
        #expect(await writer.callCount() == 4)
    }

    // MARK: - Test 1: pump with fake encoder sets bit 27 and writes spans

    @Test("a batch is one publication: begin before the first write, end after the last")
    func batchIsOnePublication() async throws {
        let context = FakeContext(items: fiveItems())
        let writer = FakeWriter()
        let result = try await SpanEncodeDuty._encodeBatch(
            context: context, encoder: FakeEncoder(windowWords: 3, maxSpans: 4), writer: writer, limit: 64, now: t0)
        #expect(result.encoded == 5)
        let events = await writer.events
        #expect(events == ["begin"] + Array(repeating: "write", count: 5) + ["end"])
    }

    @Test("pump with fake encoder: 5 drawers encoded, bit 27 set, span rows written")
    func pumpWithFakeEncoderSetsBitAndWritesSpans() async throws {
        let items = fiveItems()
        let context = FakeContext(items: items)
        let writer = FakeWriter()
        let encoder = FakeEncoder(windowWords: 3, maxSpans: 4)

        // One pump: all five items are pending (bit 27 clear).
        let result = try await SpanEncodeDuty._encodeBatch(
            context: context,
            encoder: encoder,
            writer: writer,
            limit: 64,
            now: t0)

        // Contract: all five encoded, zero skipped, zero failed.
        #expect(result.encoded == 5,
            "all 5 drawers must be encoded in one pump")
        #expect(result.skipped == 0, "no empty-content drawers → zero skipped")
        #expect(result.failed == 0, "fake encoder never throws → zero failed")

        #expect(result.encodedSourceIDs == items.map(\.id))
        // Bit 27 must be set on all five drawers.
        for i in 0..<5 {
            let id = "drawer-\(i)"
            let indexed = await context.isIndexed(id)
            #expect(indexed, "drawer \(id) must have bit 27 set after encoding")
        }

        // Span rows must have been written (call count = 5, one per drawer).
        let callCount = await writer.callCount()
        #expect(callCount == 5, "writer must have been called once per drawer")

        // Verify span count ≥ 1 for a non-empty drawer (Spanner.spans governs exact count).
        let spanCount = await writer.spanCount(for: "drawer-0")
        #expect(spanCount >= 1, "at least one span must be written for a non-empty drawer")

        // Second pump: all bits set, nothing pending.
        // Failure mode: a drawer encoded twice would have bit 27 set from the
        // first pump, so pending returns zero — result2 must be all-zero.
        let result2 = try await SpanEncodeDuty._encodeBatch(
            context: context,
            encoder: encoder,
            writer: writer,
            limit: 64,
            now: t0)
        #expect(result2.encoded == 0,
            "second pump must encode 0 (all bits already set)")
    }

    struct WrongCountEncoder: SpanEncoder {
        let spec = FakeEncoder().spec
        func encodeQuery(_ text: String) async throws -> [Float] { [0.5, -0.5, 0.25, -0.25] }
        func encodeSpans(_ spans: [String]) async throws -> [[Float]] { [] }
    }

    static let firstFailureRows: [(name: String, encoder: any SpanEncoder, kind: SpanEncodeFailureKind?, failed: Int, encoded: Int)] = [
        ("inferenceFailed", ScriptedSpanEncoder(failure: .inferenceFailed("x")), .inferenceFailed, 5, 0),
        ("loadFailed", ScriptedSpanEncoder(failure: .loadFailed("x")), .loadFailed, 5, 0),
        ("modelUnavailable", ScriptedSpanEncoder(failure: .modelUnavailable("x")), .loadFailed, 5, 0),
        ("tokenizerMismatch", ScriptedSpanEncoder(failure: .tokenizerMismatch(expected: "a", actual: "b")), .loadFailed, 5, 0),
        ("engineRefused", ScriptedSpanEncoder(failure: .engineRefused("x")), .engineRefused, 5, 0),
        ("wrongVectorCount", WrongCountEncoder(), .wrongVectorCount, 5, 0),
        ("live", FakeEncoder(), nil, 0, 5),
    ]

    @Test("a batch names the kind of its first drawer encode failure", arguments: firstFailureRows)
    func batchFirstFailureKind(
        row: (name: String, encoder: any SpanEncoder, kind: SpanEncodeFailureKind?, failed: Int, encoded: Int)
    ) async throws {
        let result = try await SpanEncodeDuty._encodeBatch(
            context: FakeContext(items: fiveItems()), encoder: row.encoder, writer: FakeWriter(), limit: 64, now: t0)
        #expect(result.firstFailure == row.kind, "\(row.name)")
        #expect(result.failed == row.failed, "\(row.name)")
        #expect(result.encoded == row.encoded, "\(row.name)")
    }

    final class GateEnteringEncoder: SpanEncoder, @unchecked Sendable {
        let spec = EncoderModelSpec(
            modelID: "gate-model", modelVersion: "v1", dim: 4, queryPrefix: "Q:", docPrefix: "D:", pooling: .mean,
            tokenizerHash: "abc123", windowWords: 2, overlapDivisor: 2, maxSpans: 64, maxSequence: 512)
        let gate: ForegroundGate
        let enterOnCall: Int?
        let wrongCountOnCall: Int?
        let fatalOnCall: Int?
        private let lock = NSLock()
        private var _calls = 0
        var calls: Int { lock.withLock { _calls } }

        init(gate: ForegroundGate, enterOnCall: Int?, wrongCountOnCall: Int?, fatalOnCall: Int?) {
            self.gate = gate
            self.enterOnCall = enterOnCall
            self.wrongCountOnCall = wrongCountOnCall
            self.fatalOnCall = fatalOnCall
        }

        func encodeQuery(_ text: String) async throws -> [Float] { [0.5, -0.5, 0.25, -0.25] }

        func encodeSpans(_ spans: [String]) async throws -> [[Float]] {
            let call = lock.withLock { _calls += 1; return _calls }
            if call == enterOnCall { gate.enter() }
            if call == fatalOnCall { throw EncoderError.modelDead("x") }
            let vectors: [[Float]] = spans.map { _ in [0.5, -0.5, 0.25, -0.25] }
            return call == wrongCountOnCall ? Array(vectors.dropFirst()) : vectors
        }
    }

    static let giveWayRows: [(name: String, busyBefore: Bool, enterOnCall: Int?, wrongCountOnCall: Int?,
                              fatalOnCall: Int?, encoded: Int, failed: Int, calls: Int, gaveWay: Bool,
                              indexed: [Bool])] = [
        ("gate never entered", false, nil, nil, nil, 5, 0, 3, false, [true, true, true, true, true]),
        ("entered during call 1", false, 1, nil, nil, 0, 0, 1, true, [false, false, false, false, false]),
        ("busy before the batch", true, nil, nil, nil, 0, 0, 0, true, [false, false, false, false, false]),
        ("entered in the per-drawer fallback", false, 2, 1, nil, 0, 0, 2, true, [false, false, false, false, false]),
        ("lane-fatal on group 2", false, nil, nil, 2, 2, 0, 2, false, [true, true, false, false, false]),
    ]

    @Test("a batch encodes in span groups and gives way between them", arguments: giveWayRows)
    func batchGivesWayBetweenSpanGroups(
        row: (name: String, busyBefore: Bool, enterOnCall: Int?, wrongCountOnCall: Int?, fatalOnCall: Int?,
              encoded: Int, failed: Int, calls: Int, gaveWay: Bool, indexed: [Bool])
    ) async throws {
        let ids = (0..<5).map { "drawer-\($0)" }
        let context = FakeContext(items: ids.indices.map { index in
            (id: ids[index], content: (0..<33).map { "d\(index)w\($0)" }.joined(separator: " "))
        })
        let writer = FakeWriter()
        let gate = ForegroundGate()
        if row.busyBefore { gate.enter() }
        let encoder = GateEnteringEncoder(
            gate: gate, enterOnCall: row.enterOnCall, wrongCountOnCall: row.wrongCountOnCall, fatalOnCall: row.fatalOnCall)

        let result = try await SpanEncodeDuty._encodeBatch(
            context: context, encoder: encoder, writer: writer, limit: 64, gate: gate, now: t0)

        #expect(result.encoded == row.encoded, "\(row.name)")
        #expect(result.failed == row.failed, "\(row.name)")
        #expect(result.gaveWay == row.gaveWay, "\(row.name)")
        #expect(encoder.calls == row.calls, "\(row.name)")
        #expect(await writer.callCount() == row.encoded, "\(row.name)")
        var indexed: [Bool] = []
        for id in ids { indexed.append(await context.isIndexed(id)) }
        #expect(indexed == row.indexed, "\(row.name)")
    }

    @Test("span groups fill greedily up to the cap; a drawer always enters an empty group")
    func spanEncodeGroupsRows() {
        let rows: [(spans: [Int], groups: [Range<Int>])] = [
            ([], []),
            ([32, 32, 32, 32, 32], [0..<2, 2..<4, 4..<5]),
            ([10, 10, 10], [0..<3]),
            ([70, 10], [0..<1, 1..<2]),
            ([10, 70], [0..<1, 1..<2]),
            ([64, 1], [0..<1, 1..<2]),
        ]
        for row in rows {
            var ranges: [Range<Int>] = []
            for count in row.spans {
                let start = ranges.last?.upperBound ?? 0
                ranges.append(start..<(start + count))
            }
            #expect(SpanEncodeDuty.spanEncodeGroups(ranges, maxSpans: 64) == row.groups, "\(row.spans)")
        }
    }

    @Test("an encode-failing batch record and its drain detail suffix")
    func spanEncodeFailingFromBatch() {
        let rows: [(batch: SpanEncodeBatchResult, suffix: String?)] = [
            (SpanEncodeBatchResult(encoded: 0, skipped: 0, failed: 3, firstFailure: .inferenceFailed),
             "; encode failing: 3 (inference failed)"),
            (SpanEncodeBatchResult(encoded: 0, skipped: 1, failed: 2, firstFailure: .wrongVectorCount),
             "; encode failing: 2 (wrong vector count)"),
            (SpanEncodeBatchResult(encoded: 1, skipped: 0, failed: 3, firstFailure: .inferenceFailed), nil),
            (SpanEncodeBatchResult(encoded: 0, skipped: 2, failed: 0), nil),
            (SpanEncodeBatchResult(encoded: 0, skipped: 0, failed: 2), nil),
        ]
        for row in rows {
            #expect(SpanEncodeFailing(batch: row.batch)?.laneDetailSuffix == row.suffix)
        }
        #expect(SpanEncodeFailureKind.inferenceFailed.rawValue == "inference failed")
        #expect(SpanEncodeFailureKind.loadFailed.rawValue == "load failed")
        #expect(SpanEncodeFailureKind.engineRefused.rawValue == "engine refused")
        #expect(SpanEncodeFailureKind.wrongVectorCount.rawValue == "wrong vector count")
    }
}
