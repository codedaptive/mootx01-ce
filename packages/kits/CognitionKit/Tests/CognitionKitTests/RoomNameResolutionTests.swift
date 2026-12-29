// RoomNameResolutionTests.swift
//
// The shared room-name helper the recall recipes route every resolver call
// through, and the row projections that similar, transcript and shaped
// (balanced and selected-signal) recall run. Similar and transcript recall
// need a trained LSA lane or an applied strict rerank to yield rows, which no
// in-kit fixture provides, so their room rule is gated here on the exact
// projection their `run` calls, with constructed hits.

import Testing
import Foundation
@testable import GeniusLocusKit
import LocusKit
@testable import CognitionKit

/// Records every id list a resolver is handed.
private actor ResolverLog {
    var calls: [[String]] = []
    func record(_ ids: [String]) { calls.append(ids) }
}

@Suite("RoomNameResolution")
struct RoomNameResolutionTests {

    private static let seedTime = Date(timeIntervalSinceReferenceDate: 1_000_000)

    /// Display names for one known parent node; every other id is unknown.
    private static let names: RoomNameResolution.NodeNames = [
        "node-ledger": (wing: "ops", room: "ledger")
    ]

    /// A hydrated hit whose drawer sits under `parentNodeId`.
    private func hit(_ id: String, parentNodeId: String, score: Float) -> RecallHit {
        let drawer = Drawer(
            id: id, content: "body \(id)", parentNodeId: parentNodeId,
            addedBy: "tester", filedAt: Self.seedTime, embeddingModelID: "test-model-v1")
        return RecallHit(
            id: id, drawer: drawer, sources: [],
            score: RecallScoreVector(
                locus: 0, bm25: score, vector: 0, fieldFit: 0, coOccurrence: 0, temporal: 0,
                graph: 0, preference: 0, redundancyPenalty: 0, final: score, dense: 0),
            explanation: [])
    }

    // MARK: - Helper

    @Test("nil and empty ids are dropped and duplicates collapse")
    func cleansIds() {
        #expect(RoomNameResolution.parentNodeIDs(["", "a", "a", nil]) == ["a"])
    }

    @Test("cleaned ids are sorted")
    func sortsIds() {
        #expect(RoomNameResolution.parentNodeIDs(["c", "a", "b", "a"]) == ["a", "b", "c"])
    }

    @Test("the resolver is not called when no id is left")
    func emptySkipsResolver() async throws {
        let log = ResolverLog()
        let names = try await RoomNameResolution.resolve([nil, "", nil]) { ids in
            await log.record(ids)
            return [:]
        }
        #expect(names.isEmpty)
        #expect(await log.calls.isEmpty)
    }

    @Test("the resolver receives the cleaned, sorted ids once")
    func resolverGetsCleanIds() async throws {
        let log = ResolverLog()
        _ = try await RoomNameResolution.resolve(["b", "", nil, "a", "b"]) { ids in
            await log.record(ids)
            return [:]
        }
        #expect(await log.calls == [["a", "b"]])
    }

    @Test("room is the display name, empty when nil, empty or unknown")
    func roomLookup() {
        #expect(RoomNameResolution.room("node-ledger", in: Self.names) == "ledger")
        #expect(RoomNameResolution.room("node-orphan", in: Self.names) == "")
        #expect(RoomNameResolution.room("", in: Self.names) == "")
        #expect(RoomNameResolution.room(nil, in: Self.names) == "")
    }

    // MARK: - Projections (similar, transcript, shaped balanced)

    @Test("hit projection carries the display name, empty for an unknown node")
    func hitProjectionRooms() {
        let hits = [hit("d1", parentNodeId: "node-ledger", score: 0.9),
                    hit("d2", parentNodeId: "node-orphan", score: 0.4)]
        let matches = RoomNameResolution.preciseMatches(hits: hits, nodeNames: Self.names)
        #expect(matches.map(\.id) == ["d1", "d2"])
        #expect(matches.map(\.room) == ["ledger", ""])
        #expect(matches.map(\.content) == ["body d1", "body d2"])
        #expect(matches.map(\.score) == [Double(Float(0.9)), Double(Float(0.4))])
    }

    // MARK: - Selected-signal projection (shaped recall signal path)

    @Test("signal projection carries the display name and leaves the read untouched")
    func signalProjectionRooms() {
        let result = SignalReadResult(
            items: [SignalReadItem(id: "d1", room: "node-ledger", content: "one", score: 0.8),
                    SignalReadItem(id: "d2", room: "node-orphan", content: "two", score: 0.3)],
            readReceipt: SignalReadReceipt(
                requestedSignal: SignalSelector(kind: .dense, model: "lsa", scope: .estate),
                scope: .estate, availability: "available"))
        let matches = RoomNameResolution.signalMatches(result, nodeNames: Self.names)
        #expect(matches.map(\.room) == ["ledger", ""])
        #expect(matches.allSatisfy { $0.eventTime == nil })
        #expect(result.items.map(\.room) == ["node-ledger", "node-orphan"])
    }

    @Test("a non-sources signal read projects no rows")
    func signalProjectionContainersEmpty() {
        let result = SignalReadResult(
            resultKind: "containers",
            items: [SignalReadItem(id: "c1", room: "node-ledger", content: "one", score: 0.8)],
            readReceipt: SignalReadReceipt(
                requestedSignal: SignalSelector(kind: .centroid, model: "arctic", scope: .estate),
                scope: .estate, availability: "available"))
        #expect(RoomNameResolution.signalMatches(result, nodeNames: Self.names).isEmpty)
    }
}
