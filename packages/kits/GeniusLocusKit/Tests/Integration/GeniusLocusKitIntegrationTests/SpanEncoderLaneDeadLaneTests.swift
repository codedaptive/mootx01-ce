import Testing
import CorpusKit
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

@Suite struct SpanEncoderLaneDeadLaneTests {
    @Test func registeringLiveEncoderCannotReviveDeadLane() async throws {
        let kit = GeniusLocusKit()
        let handle = try await kit.openFakeEstate(spec: .floor)
        let generation = await kit.derivedRebuildGenerations[handle]
        await kit.turnSpanEncoderLaneOff(for: handle, openGeneration: generation, spec: .floor, cause: "dead")
        await kit.registerSpanEncoder(ScriptedSpanEncoder(), for: handle)
        #expect(await kit.registeredSpanEncoder(for: handle) is DeadSpanEncoderLane)
        #expect(await kit.spanEncoderLaneDeadCause(for: handle) == "dead")
    }

    @Test func fatalErrorFromDistinctBulkEncoderTurnsLaneOff() async throws {
        let kit = GeniusLocusKit()
        let handle = try await kit.openFakeEstate(spec: .floor)
        await kit.registerSpanEncoder(ScriptedSpanEncoder(), for: handle)
        await kit.setEncoderComputeUnits(EncoderComputeUnits(compute: .gpu, bulk: .cpu))
        let base = ScriptedSpanEncoder(failure: .modelDead("broken"))
        await kit.setModelDirectoryResolver(ActivationDirectory())
        await kit.installSpanEncoderMaker { _, _, _, _ in base }
        await kit.setTestEncoderBatchRead { _ in 8 }
        let bulk = try #require(await kit.spanEncoder(for: handle, lane: .bulk, now: fixedReferenceTime))
        await #expect(throws: EncoderError.modelDead("broken")) { try await bulk.encodeSpans(["span"]) }
        #expect(await base.batches.count == 1)
        #expect(await kit.spanEncoderLaneDeadCause(for: handle) == "encode model dead (broken)")
    }
}
