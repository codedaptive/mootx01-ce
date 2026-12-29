import Foundation
import Testing
import CorpusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import SynapseKit
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

// SpanEncoderLaneIntegrationGuardTests: the drawer span-encode duty and a supplied encoder after a fatal
// encoder error.

extension SpanEncoderLaneIntegrationGuardTests {
    @Test func drawerFatalDoesNotReattemptForOwedFacts() async throws {
        let (kit, handle, estate, _) = try await makeKit(owner: "fatal-drawer-then-facts")
        try await kit.provisionEmbeddingProvider(GeniusLocusKit.encoderProviderID, for: handle)
        try await captureDrawer(kit, handle, tag: "one")
        try await addKGFact(kit, handle, subject: "owed fact", now: now)
        #expect(try await kit.dutyDebt(.spanEncode, in: handle, now: now) >= 1)
        #expect(try await estate.countFactVectorDebt() == 1)
        let encoder = ScriptedSpanEncoder(failure: .modelDead("broken"))
        await kit.registerSpanEncoder(encoder, for: handle)
        await kit.setEncoderComputeUnits(EncoderComputeUnits(compute: .gpu, bulk: .gpu))
        await kit.setTestEncoderBatchRead { _ in 8 }
        #expect(try await kit.runSpanEncodeBatch(handle: handle, now: now) == 0)
        #expect(await encoder.reattempts == 1)
        #expect(await kit.spanEncoderLaneDeadCause(for: handle) != nil)
        try await kit.close(handle)
    }

    @Test func drawerDutyStopsAfterFatalBatchAndKeepsDebt() async throws {
        let (kit, handle, _, _) = try await makeKit(owner: "fatal-drawers")
        try await kit.provisionEmbeddingProvider(GeniusLocusKit.encoderProviderID, for: handle)
        for i in 0..<3 { try await captureDrawer(kit, handle, tag: "\(i)") }
        let owed = try await kit.dutyDebt(.spanEncode, in: handle, now: now)
        #expect(owed >= 3)
        let encoder = ScriptedSpanEncoder(failure: .modelDead("broken"))
        await kit.registerSpanEncoder(encoder, for: handle)
        await kit.setEncoderComputeUnits(EncoderComputeUnits(compute: .gpu, bulk: .gpu))
        await kit.setTestEncoderBatchRead { _ in 8 }
        #expect(try await kit.runSpanEncodeBatch(handle: handle, now: now) == 0)
        #expect(await encoder.batches.count == 1)
        #expect(try await kit.dutyDebt(.spanEncode, in: handle, now: now) == owed)
        try await kit.close(handle)
    }

    @Test func drawerDutyStopsAfterFatalFallbackAndKeepsDebt() async throws {
        let (kit, handle, _, _) = try await makeKit(owner: "fatal-drawer-fallback")
        try await kit.provisionEmbeddingProvider(GeniusLocusKit.encoderProviderID, for: handle)
        for i in 0..<3 { try await captureDrawer(kit, handle, tag: "\(i)") }
        let owed = try await kit.dutyDebt(.spanEncode, in: handle, now: now)
        #expect(owed >= 3)
        let encoder = FatalFallbackEncoder()
        await kit.registerSpanEncoder(encoder, for: handle)
        await kit.setEncoderComputeUnits(EncoderComputeUnits(compute: .gpu, bulk: .gpu))
        await kit.setTestEncoderBatchRead { _ in 8 }
        #expect(try await kit.runSpanEncodeBatch(handle: handle, now: now) == 0)
        #expect(await encoder.calls == 2)
        #expect(try await kit.dutyDebt(.spanEncode, in: handle, now: now) == owed)
        try await kit.close(handle)
    }

    @Test func suppliedEncoderFatalErrorTurnsLaneOff() async throws {
        let (kit, handle, _, store) = try await makeKit(owner: "fatal-supplied")
        try await captureDrawer(kit, handle, tag: "one")
        let encoder = ScriptedSpanEncoder(failure: .deadlineExceeded("late"))
        _ = try await kit.runSpanEncodeBatch(handle: handle, encoder: encoder, store: store, limit: 8, now: now)
        #expect(await encoder.batches.count == 1)
        #expect(await kit.spanEncoderLaneDeadCause(for: handle) == "encode deadline exceeded (late)")
        try await kit.close(handle)
    }

    @Test func suppliedEncoderIsNotCalledWhenLaneIsDead() async throws {
        let (kit, handle, _, store) = try await makeKit(owner: "dead-supplied")
        try await captureDrawer(kit, handle, tag: "one")
        let generation = await kit.derivedRebuildGenerations[handle]
        await kit.turnSpanEncoderLaneOff(for: handle, openGeneration: generation, spec: .floor, cause: "dead")
        let encoder = ScriptedSpanEncoder(failure: .modelDead("wrong call"))
        _ = try await kit.runSpanEncodeBatch(handle: handle, encoder: encoder, store: store, limit: 8, now: now)
        #expect(await encoder.batches.isEmpty)
        #expect(await kit.spanEncoderLaneDeadCause(for: handle) == "dead")
        try await kit.close(handle)
    }
}
