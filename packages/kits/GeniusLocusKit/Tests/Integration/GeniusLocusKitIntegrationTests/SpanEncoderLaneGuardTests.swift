import Foundation
import Testing
import CorpusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import SynapseKit
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

// SpanEncoderLaneIntegrationGuardTests: the suite, and the fact-vector passes that stop after a fatal
// encoder batch. The drawer-duty and supplied-encoder cases are in SpanEncoderLaneGuardTests+DrawerDuty.swift,
// the helpers in SpanEncoderLaneGuardTestsSupport.swift.

@Suite struct SpanEncoderLaneIntegrationGuardTests {
    let now = Date(timeIntervalSince1970: 1_750_000_000)

    @Test func fatalFactBatchAttemptsNoFacts() async throws {
        let (kit, handle, estate, store) = try await makeKit(owner: "fatal-fact-batch")
        var facts = [KGFact]()
        for i in 0..<3 { facts.append(try await addKGFact(kit, handle, subject: "subject \(i)", now: now)) }
        let encoder = ScriptedSpanEncoder(failure: .modelDead("broken"))
        let result = try await kit.encodeFactVectors(handle, estate: estate, facts: facts, encoder: encoder,
                                                     store: store, now: now, openGeneration: nil)
        #expect(result.encoded == 0)
        #expect(result.failed == 0)
        #expect(result.lastAttemptedID == nil)
        #expect(await encoder.batches.count == 1)
        #expect(try await estate.countFactVectorDebt() == 3)
        try await kit.close(handle)
    }

    @Test func fatalFactFallbackStopsBeforeNextFact() async throws {
        let (kit, handle, estate, store) = try await makeKit(owner: "fatal-fact-fallback")
        var facts = [KGFact]()
        for i in 0..<3 { facts.append(try await addKGFact(kit, handle, subject: "subject \(i)", now: now)) }
        let encoder = FatalFallbackEncoder()
        let result = try await kit.encodeFactVectors(handle, estate: estate, facts: facts, encoder: encoder,
                                                     store: store, now: now, openGeneration: nil)
        #expect(result.encoded == 0)
        #expect(result.failed == 0)
        #expect(result.lastAttemptedID == nil)
        #expect(await encoder.calls == 2)
        #expect(try await estate.countFactVectorDebt() == 3)
        try await kit.close(handle)
    }

    @Test func owedFactsStopAfterFatalBatch() async throws {
        let (kit, handle, estate, storage) = try await countingKit(owner: "fatal-owed")
        for i in 0..<3 { try await addKGFact(kit, handle, subject: "subject \(i)", now: now) }
        #expect(try await estate.countFactVectorDebt() == 3)
        let encoder = ScriptedSpanEncoder(failure: .modelDead("broken"))
        await kit.registerSpanEncoder(encoder, for: handle)
        await kit.setEncoderComputeUnits(EncoderComputeUnits(compute: .gpu, bulk: .gpu))
        await kit.setTestEncoderBatchRead { _ in 2 }
        storage.resetDebtPageReads()
        #expect(try await kit.encodeOwedFactVectors(handle, now: now) == 0)
        #expect(storage.debtPageReads == 1)
        #expect(await encoder.batches.count == 1)
        #expect(try await estate.countFactVectorDebt() == 3)
        try await kit.close(handle)
    }

    @Test(arguments: [false, true]) func deferredCloseLeavesFactsOwedWhenUnavailable(_ draining: Bool) async throws {
        let (kit, handle, estate, storage) = try await countingKit(owner: "deferred-unavailable")
        let spec = EncoderModelSpec(modelID: "deferred-test", modelVersion: "v1", dim: 2,
                                    queryPrefix: "", docPrefix: "", pooling: .mean, tokenizerHash: "test",
                                    windowWords: 4, overlapDivisor: 2, maxSpans: 4, maxSequence: 256)
        let encoder = ScriptedSpanEncoder(spec: spec)
        await kit.registerSpanEncoder(encoder, for: handle)
        await kit.setEncoderComputeUnits(EncoderComputeUnits(compute: .gpu, bulk: .gpu))
        let control = try await addKGFact(kit, handle, subject: "control", now: now)
        let indexed = try #require(try await estate.allKGFacts().first { $0.id == control.id })
        try #require(indexed.isFactVectorsIndexed)
        let priorBatches = await encoder.batches.count
        try await kit.beginDeferredFactVectors(handle)
        let fact = try await addKGFact(kit, handle, subject: "alpha subject", now: now)
        if draining {
            await kit.forceMountState(.draining, for: handle)
        } else {
            try await kit.quiesce(handle)
        }
        storage.resetDebtPageReads()
        #expect(try await kit.endDeferredFactVectors(handle, now: now) == 0)
        #expect(storage.debtPageReads == 0)
        #expect(await encoder.batches.count == priorBatches)
        #expect(await kit.factVectorDeferrals[handle] == nil)
        let stored = try #require(try await estate.allKGFacts().first { $0.id == fact.id })
        #expect(!stored.isFactVectorsIndexed)
    }

    @Test(arguments: [false, true]) func deferredFactsStopAfterMidBatchQuiesce(_ draining: Bool) async throws {
        let (kit, handle, estate, _) = try await countingKit(owner: "mid-batch-deferred")
        try await kit.beginDeferredFactVectors(handle)
        for i in 0..<2 { try await addKGFact(kit, handle, subject: "subject \(i)", now: now) }
        let encoder = QuiescingBatchEncoder(kit: kit, handle: handle, draining: draining)
        await kit.registerSpanEncoder(encoder, for: handle)
        await kit.setEncoderComputeUnits(EncoderComputeUnits(compute: .gpu, bulk: .gpu))
        await kit.setTestEncoderBatchRead { _ in 1 }
        #expect(try await kit.endDeferredFactVectors(handle, now: now) == 1)
        #expect(await encoder.batches == 1)
        #expect(try await estate.countFactVectorDebt() == 1)
        try await kit.close(handle)
    }

    @Test func deferredFactsStopAfterFatalBatch() async throws {
        let (kit, handle, estate, storage) = try await countingKit(owner: "fatal-deferred")
        try await kit.beginDeferredFactVectors(handle)
        for i in 0..<3 { try await addKGFact(kit, handle, subject: "subject \(i)", now: now) }
        let encoder = ScriptedSpanEncoder(failure: .modelDead("broken"))
        await kit.registerSpanEncoder(encoder, for: handle)
        await kit.setTestEncoderBatchRead { _ in 2 }
        storage.resetDebtPageReads()
        #expect(try await kit.endDeferredFactVectors(handle, now: now) == 0)
        #expect(storage.debtPageReads == 1)
        #expect(await encoder.batches.count == 1)
        #expect(try await estate.countFactVectorDebt() == 3)
        try await kit.close(handle)
    }
}
