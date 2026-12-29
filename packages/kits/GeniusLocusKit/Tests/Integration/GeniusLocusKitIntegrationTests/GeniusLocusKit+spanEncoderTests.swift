import Foundation
import Testing
import CorpusKit
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

private actor BulkBuilds {
    private(set) var count = 0
    func make(_ spec: EncoderModelSpec) -> any SpanEncoder {
        count += 1
        return ScriptedSpanEncoder(spec: spec)
    }
}

@Suite struct SpanEncoderTests {
    @Test func laneOffDuringBatchReadDoesNotMakeBulkEncoder() async throws {
        let kit = GeniusLocusKit()
        let spec = EncoderModelSpec.floor
        let handle = try await kit.openFakeEstate(spec: spec)
        await kit.registerSpanEncoder(ScriptedSpanEncoder(spec: spec), for: handle)
        await kit.setEncoderComputeUnits(EncoderComputeUnits(compute: .gpu, bulk: .cpu))
        let builds = BulkBuilds()
        await kit.setModelDirectoryResolver(ActivationDirectory())
        await kit.installSpanEncoderMaker { spec, _, _, _ in await builds.make(spec) }
        let (started, startedSignal) = AsyncStream<Void>.makeStream()
        let (release, releaseSignal) = AsyncStream<Void>.makeStream()
        await kit.setTestEncoderBatchRead { _ in
            startedSignal.yield(())
            for await _ in release {}
            return 8
        }
        let task = Task { await kit.spanEncoder(for: handle, lane: .bulk, now: fixedReferenceTime) }
        var iterator = started.makeAsyncIterator()
        _ = await iterator.next()
        let generation = await kit.derivedRebuildGenerations[handle]
        await kit.turnSpanEncoderLaneOff(for: handle, openGeneration: generation, spec: spec, cause: "test")
        releaseSignal.finish()
        let result = await task.value
        #expect(await builds.count == 0)
        #expect(result == nil)
        startedSignal.finish()
        await kit.fakeClose(handle)
    }

    @Test func laterOpenDuringBatchReadDoesNotMakeBulkEncoder() async throws {
        let kit = GeniusLocusKit()
        let handle = try await kit.openFakeEstate(spec: .floor)
        await kit.registerSpanEncoder(ScriptedSpanEncoder(), for: handle)
        await kit.setEncoderComputeUnits(EncoderComputeUnits(compute: .gpu, bulk: .cpu))
        let builds = BulkBuilds()
        await kit.setModelDirectoryResolver(ActivationDirectory())
        await kit.installSpanEncoderMaker { spec, _, _, _ in await builds.make(spec) }
        let (started, startedSignal) = AsyncStream<Void>.makeStream()
        let (release, releaseSignal) = AsyncStream<Void>.makeStream()
        await kit.setTestEncoderBatchRead { _ in
            startedSignal.yield(())
            for await _ in release {}
            return 8
        }
        let task = Task { await kit.spanEncoder(for: handle, lane: .bulk, now: fixedReferenceTime) }
        var iterator = started.makeAsyncIterator()
        _ = await iterator.next()
        await kit.fakeLaterOpen(handle)
        releaseSignal.finish()
        _ = await task.value
        #expect(await builds.count == 0)
        startedSignal.finish()
        await kit.fakeClose(handle)
    }

    @Test func sharedComputeUnitUsesRecallEncoderForBulk() async throws {
        let kit = GeniusLocusKit()
        let handle = try await kit.openFakeEstate(spec: .floor)
        let recall = ScriptedSpanEncoder()
        await kit.registerSpanEncoder(recall, for: handle)
        await kit.setEncoderComputeUnits(EncoderComputeUnits(compute: .gpu, bulk: .gpu))
        let builds = BulkBuilds()
        await kit.setModelDirectoryResolver(ActivationDirectory())
        await kit.installSpanEncoderMaker { spec, _, _, _ in await builds.make(spec) }
        let result = await kit.spanEncoder(for: handle, lane: .bulk, now: fixedReferenceTime)
        #expect((result as? ScriptedSpanEncoder) === recall)
        #expect(await builds.count == 0)
        await kit.fakeClose(handle)
    }
}
