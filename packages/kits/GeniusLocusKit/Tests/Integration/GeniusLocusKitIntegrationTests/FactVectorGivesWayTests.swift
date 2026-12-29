import Foundation
import os
import Testing
import CorpusKit
import GeniusLocusKitTestSupport
@testable import LocusKit
@_spi(Testing) @testable import GeniusLocusKit

@Suite struct FactVectorGivesWayTests {
    static let now = Date(timeIntervalSince1970: 1_790_000_000)
    static let spec = EncoderModelSpec(modelID: "stub-fact-encoder-w4", modelVersion: "v1", dim: 2,
        queryPrefix: "", docPrefix: "", pooling: .mean, tokenizerHash: "stub", windowWords: 4,
        overlapDivisor: 2, maxSpans: 4, maxSequence: 256)

    @Test(arguments: [
        "busyAtStartWritesNothing",
        "busyBetweenChunksStopsAfterThatChunk",
        "owedFactsStayOwed",
        "busyWithNothingOwed"
    ])
    func factVectorGivesWay(_ scenario: String) async throws {
        let (kit, handle, estate, store) = try await makeKit(owner: "fact-vector-gives-way")
        defer { Task { try? await kit.close(handle) } }
        let gate = kit.foregroundGate
        defer { if gate.isBusy { gate.leave() } }
        let empty = scenario == "busyWithNothingOwed"
        let busyAtStart = scenario == "busyAtStartWritesNothing" || empty
        let count = empty ? 0 : (busyAtStart ? 3 : 10)
        let ids = (0..<count).map { String(format: "fact-gate-%02d", $0 + 1) }
        for id in ids {
            try await kit.captureKGFact(handle, id: id, subject: "alpha project", predicate: "is owned by",
                                        object: "the beta team", now: Self.now)
        }
        #expect(try await estate.countFactVectorDebt() == ids.count)
        #expect(await kit.factVectorCursors[handle] == nil)
        let calls = OSAllocatedUnfairLock<Int>(initialState: 0)
        if busyAtStart { gate.enter() }
        let encoder = ScriptedSpanEncoder(spec: Self.spec)

        let result = try await ForegroundGate.$factWriteChunkProbe.withValue({
            let count = calls.withLock { value in value += 1; return value }
            if count == 2 { gate.enter() }
        }) {
            try await kit.runFactVectorBatch(handle: handle, encoder: encoder, store: store,
                                             limit: 16, now: Self.now)
        }

        let written = busyAtStart ? 0 : 8
        #expect(result.encoded == written)
        #expect(result.gaveWay == !empty)
        #expect(try await estate.countFactVectorDebt() == (empty ? 0 : (busyAtStart ? 3 : 2)))
        #expect(await kit.factVectorCursors[handle] == (busyAtStart ? nil : "fact-gate-08"))
        if !busyAtStart { #expect(calls.withLock { $0 } == 2) }
        for (index, id) in ids.enumerated() {
            let rows = try await store.spanVectors(itemIDs: [id], modelID: encoder.spec.modelID)[id] ?? []
            #expect(rows.count == (index < written ? 2 : 0))
        }

        if scenario == "busyAtStartWritesNothing" {
            gate.leave()
            try await kit.captureKGFact(handle, id: "fact-gate-04", subject: "alpha project",
                                        predicate: "is owned by", object: "the beta team", now: Self.now)
            let next = try await kit.runFactVectorBatch(handle: handle, encoder: encoder,
                                                         store: store, limit: 1, now: Self.now)
            #expect(next.encoded == 1)
            #expect(try await store.spanVectors(itemIDs: ["fact-gate-01"], modelID: encoder.spec.modelID)["fact-gate-01"]?.count == 2)
            #expect((try await store.spanVectors(itemIDs: ["fact-gate-04"], modelID: encoder.spec.modelID)["fact-gate-04"] ?? []).isEmpty)
        }
        if scenario == "owedFactsStayOwed" {
            gate.leave()
            try await kit.captureKGFact(handle, id: "fact-gate-00", subject: "alpha project",
                                        predicate: "is owned by", object: "the beta team", now: Self.now)
            let resumed = try await kit.runFactVectorBatch(handle: handle, encoder: encoder,
                                                            store: store, limit: 1, now: Self.now)
            #expect(resumed.encoded == 1)
            #expect(!resumed.gaveWay)
            #expect(try await store.spanVectors(itemIDs: ["fact-gate-09"], modelID: encoder.spec.modelID)["fact-gate-09"]?.count == 2)
            #expect((try await store.spanVectors(itemIDs: ["fact-gate-00"], modelID: encoder.spec.modelID)["fact-gate-00"] ?? []).isEmpty)
            #expect((try await store.spanVectors(itemIDs: ["fact-gate-10"], modelID: encoder.spec.modelID)["fact-gate-10"] ?? []).isEmpty)
            let next = try await kit.runFactVectorBatch(handle: handle, encoder: encoder,
                                                         store: store, limit: 1, now: Self.now)
            #expect(next.encoded == 1)
            #expect(!next.gaveWay)
            #expect(try await store.spanVectors(itemIDs: ["fact-gate-10"], modelID: encoder.spec.modelID)["fact-gate-10"]?.count == 2)
            #expect((try await store.spanVectors(itemIDs: ["fact-gate-00"], modelID: encoder.spec.modelID)["fact-gate-00"] ?? []).isEmpty)
            let wrapped = try await kit.runFactVectorBatch(handle: handle, encoder: encoder,
                                                            store: store, limit: 1, now: Self.now)
            #expect(wrapped.encoded == 1)
            #expect(!wrapped.gaveWay)
            #expect(try await store.spanVectors(itemIDs: ["fact-gate-00"], modelID: encoder.spec.modelID)["fact-gate-00"]?.count == 2)
            #expect(try await estate.countFactVectorDebt() == 0)
            for id in ids {
                let rows = try await store.spanVectors(itemIDs: [id], modelID: encoder.spec.modelID)[id] ?? []
                #expect(rows.count == 2)
            }
        }
    }

    @Test
    func factVectorGivesWayInSpanDuty() async throws {
        let (kit, handle, estate, store) = try await makeKit(owner: "fact-vector-span-gives-way")
        defer { Task { try? await kit.close(handle) } }
        for index in 1...10 {
            try await kit.captureKGFact(handle, id: String(format: "fact-span-gate-%02d", index),
                                        subject: "alpha project", predicate: "is owned by",
                                        object: "the beta team", now: Self.now)
        }
        let drawerDebt = try await estate.countSpanIndexDebt()
        #expect(try await estate.countFactVectorDebt() == 10)
        let gate = kit.foregroundGate
        defer { if gate.isBusy { gate.leave() } }
        let calls = OSAllocatedUnfairLock<Int>(initialState: 0)

        let result = try await ForegroundGate.$factWriteChunkProbe.withValue({
            let count = calls.withLock { value in value += 1; return value }
            if count == 2 { gate.enter() }
        }) {
            try await kit.spanEncodeBatchOutcome(handle: handle, encoder: ScriptedSpanEncoder(spec: Self.spec), store: store,
                                                 limit: 16, now: Self.now)
        }

        #expect(calls.withLock { $0 } == 2)
        #expect(result.units == drawerDebt + 8)
        #expect(result.gaveWay)
        #expect(try await estate.countFactVectorDebt() == 2)
    }

    @Test func spanDutyReportsFactGiveWay() async throws {
        let (kit, handle, estate, store) = try await makeKit(owner: "fact-vector-duty-requeue")
        defer { Task { try? await kit.close(handle) } }
        let encoder = ScriptedSpanEncoder(spec: Self.spec)
        _ = try await kit.runSpanEncodeBatch(handle: handle, encoder: encoder, store: store, limit: 16, now: Self.now)
        #expect(try await estate.countSpanIndexDebt() == 0)
        for index in 1...10 {
            try await kit.captureKGFact(handle, id: String(format: "fact-duty-gate-%02d", index),
                                        subject: "alpha project", predicate: "is owned by",
                                        object: "the beta team", now: Self.now)
        }
        #expect(try await estate.countSpanIndexDebt() == 0)
        #expect(try await estate.countFactVectorDebt() == 10)
        try await kit.provisionEmbeddingProvider(GeniusLocusKit.encoderProviderID, for: handle)
        await kit.setEncoderComputeUnits(EncoderComputeUnits(compute: .gpu, bulk: .gpu))
        await kit.installSpanEncoderForTesting(encoder, for: handle)
        try await kit.provisionEncoderBatch(16, for: handle)
        try #require(try await kit.enqueueDuty(.spanEncode, in: handle, now: Self.now))
        let gate = kit.foregroundGate
        defer { if gate.isBusy { gate.leave() } }
        let calls = OSAllocatedUnfairLock<Int>(initialState: 0)
        let report = try await ForegroundGate.$factWriteChunkProbe.withValue({
            let count = calls.withLock { value in value += 1; return value }
            if count == 2 { gate.enter() }
        }) {
            try await kit.drainDuty(.spanEncode, in: handle, now: Self.now)
        }
        #expect(calls.withLock { $0 } == 2)
        #expect(report.jobsRun == 1)
        #expect(report.unitsPaid == 8)
        #expect(try await estate.countFactVectorDebt() == 2)
        for index in 1...10 {
            let id = String(format: "fact-duty-gate-%02d", index)
            let rows = try await store.spanVectors(itemIDs: [id], modelID: encoder.spec.modelID)[id] ?? []
            #expect(rows.count == (index <= 8 ? 2 : 0))
        }
        gate.leave()
        let resumed = try await kit.drainDuty(.spanEncode, in: handle, now: Self.now)
        #expect(resumed.jobsRun == 1)
        #expect(resumed.unitsPaid >= 2)
        #expect(try await estate.countFactVectorDebt() == 0)
    }
}
