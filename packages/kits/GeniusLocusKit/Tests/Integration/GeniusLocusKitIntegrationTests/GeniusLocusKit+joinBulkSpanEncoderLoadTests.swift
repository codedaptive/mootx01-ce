import Foundation
import Testing
import CorpusKit
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

private extension GeniusLocusKit {
    func putLoading(_ task: Task<BulkSpanEncoderLoad, Never>, for handle: EstateHandle) {
        bulkSpanEncoders[handle] = .loading(task, failures: 0, startedAt: fixedReferenceTime)
    }
    func hasBulkSlot(_ handle: EstateHandle) -> Bool { bulkSpanEncoders[handle] != nil }
    func loadedBulk(_ handle: EstateHandle) -> (any SpanEncoder)? {
        if case .loaded(let encoder)? = bulkSpanEncoders[handle] { return encoder }
        return nil
    }
}

@Suite struct JoinBulkSpanEncoderLoadTests {
    @Test func finishedLoadFillsBulkSlot() async throws {
        let kit = GeniusLocusKit()
        let handle = try await kit.openFakeEstate(spec: .floor)
        let encoder = ScriptedSpanEncoder()
        let task = Task<BulkSpanEncoderLoad, Never> { .loaded(encoder) }
        await kit.putLoading(task, for: handle)
        let result = await kit.joinBulkSpanEncoderLoad(task, for: handle)
        #expect((result as? ScriptedSpanEncoder) === encoder)
        #expect((await kit.loadedBulk(handle) as? ScriptedSpanEncoder) === encoder)
        #expect(await kit.spanEncoderLaneDeadCause(for: handle) == nil)
    }

    @Test(arguments: [true, false])
    func onlyFailedLoadRecordsRetry(withdrawn: Bool) async throws {
        let kit = GeniusLocusKit()
        let handle = try await kit.openFakeEstate(spec: .floor)
        let task = Task<BulkSpanEncoderLoad, Never> { withdrawn ? .withdrawn : .failed }
        await kit.putLoading(task, for: handle)
        #expect(await kit.joinBulkSpanEncoderLoad(task, for: handle) == nil)
        switch (withdrawn, await kit.bulkSpanEncoders[handle]) {
        case (false, .failed(let failures, let retryAt)):
            #expect(failures == 1)
            #expect(retryAt == fixedReferenceTime.addingTimeInterval(30))
        case (true, .failed): Issue.record("withdrawal recorded a failure")
        case (true, _): break
        default: Issue.record("missing failure")
        }
    }

    @Test func finishedLoadAfterCloseReturnsNilWithoutRestoringSlot() async throws {
        let (kit, handle, _, _) = try await makeKit(owner: "bulk-close")
        let (stream, release) = AsyncStream<Void>.makeStream()
        let encoder = ScriptedSpanEncoder()
        let task = Task<BulkSpanEncoderLoad, Never> { for await _ in stream {}; return .loaded(encoder) }
        await kit.putLoading(task, for: handle)
        let waiting = Task { await kit.joinBulkSpanEncoderLoad(task, for: handle) }
        try await kit.close(handle)
        #expect(await kit.hasBulkSlot(handle) == false)
        release.finish()
        #expect(await waiting.value == nil)
        #expect(await kit.hasBulkSlot(handle) == false)
    }

    @Test func finishedLoadAfterLaneOffReturnsNilWithoutRestoringSlot() async throws {
        let kit = GeniusLocusKit()
        let handle = try await kit.openFakeEstate(spec: .floor)
        let (stream, release) = AsyncStream<Void>.makeStream()
        let task = Task<BulkSpanEncoderLoad, Never> { for await _ in stream {}; return .loaded(ScriptedSpanEncoder()) }
        await kit.putLoading(task, for: handle)
        let waiting = Task { await kit.joinBulkSpanEncoderLoad(task, for: handle) }
        let generation = await kit.derivedRebuildGenerations[handle]
        await kit.turnSpanEncoderLaneOff(for: handle, openGeneration: generation, spec: .floor, cause: "dead")
        release.finish()
        #expect(await waiting.value == nil)
        #expect(await kit.hasBulkSlot(handle) == false)
        #expect(await kit.registeredSpanEncoder(for: handle) is DeadSpanEncoderLane)
        #expect(await kit.spanEncoderLaneDeadCause(for: handle) == "dead")
    }

    @Test func cancelledWaitLeavesLaneAndSlotLive() async throws {
        let kit = GeniusLocusKit()
        let handle = try await kit.openFakeEstate(spec: .floor)
        let (stream, gate) = AsyncStream<Void>.makeStream()
        defer { gate.finish() }
        let task = Task<BulkSpanEncoderLoad, Never> { for await _ in stream {}; return .withdrawn }
        await kit.putLoading(task, for: handle)
        let waiting = Task { await kit.joinBulkSpanEncoderLoad(task, for: handle) }
        waiting.cancel()
        #expect(await waiting.value == nil)
        #expect(await kit.spanEncoderLaneDeadCause(for: handle) == nil)
        #expect(await kit.hasBulkSlot(handle))
    }

    @Test(arguments: [true, false])
    func joiningRequestTakesTheLoadOutcome(loadSucceeds: Bool) async throws {
        let kit = GeniusLocusKit()
        let handle = try await kit.openFakeEstate(spec: .floor)
        await kit.setTestEncoderEnvironment([:])
        await kit.setTestEncoderBatchRead { _ in 8 }
        await kit.setEncoderComputeUnits(EncoderComputeUnits(compute: .gpu, bulk: .cpu))
        await kit.installSpanEncoderMaker { spec, _, _, _ in ScriptedSpanEncoder(spec: spec) }
        await kit.setModelDirectoryResolver(DeadLaneDirectory())
        await kit.activateSpanEncoder(for: handle, seedIfAbsent: false)
        let builds = DeadLaneBuilds()
        let outcome = BulkMakerOutcome()
        let (makerRelease, makerGate) = AsyncStream<Void>.makeStream()
        let (makerStarted, makerStartedSignal) = AsyncStream<Void>.makeStream()
        let (joinerStarted, joinerStartedSignal) = AsyncStream<Void>.makeStream()
        defer { makerGate.finish(); makerStartedSignal.finish(); joinerStartedSignal.finish() }
        await kit.installSpanEncoderMaker { spec, _, _, _ in
            await builds.mark()
            makerStartedSignal.yield(())
            for await _ in makerRelease {}
            if loadSucceeds {
                await outcome.record(.returned)
                return ScriptedSpanEncoder(spec: spec)
            }
            await outcome.record(.threw)
            throw EncoderError.engineRefused("transient")
        }
        let returns = JoinerReturns()
        @Sendable func take(_ isolatedKit: isolated GeniusLocusKit) async -> (any SpanEncoder)? {
            let encoder = await isolatedKit.spanEncoder(for: handle, lane: .bulk, now: fixedReferenceTime)
            returns.mark()
            return encoder
        }
        @Sendable func join(_ isolatedKit: isolated GeniusLocusKit) async -> (any SpanEncoder)? {
            joinerStartedSignal.yield(())
            return await take(isolatedKit)
        }
        let first = Task { await take(kit) }
        var makers = makerStarted.makeAsyncIterator()
        _ = await makers.next()
        let second = Task { await join(kit) }
        var joiners = joinerStarted.makeAsyncIterator()
        _ = await joiners.next()
        _ = await kit.spanEncoderLaneDeadCause(for: handle)
        #expect(returns.count == 0)
        #expect(await outcome.outcome == nil)
        makerGate.finish()
        let b = await second.value
        let a = await first.value
        #expect(returns.count == 2)
        #expect(await outcome.outcome == (loadSucceeds ? .returned : .threw))
        #expect(await builds.count == 1)
        #expect(await kit.spanEncoderLaneDeadCause(for: handle) == nil)
        if loadSucceeds {
            let made = try #require(scripted(a))
            #expect(scripted(b) === made)
        } else {
            #expect(a == nil)
            #expect(b == nil)
            #expect(await kit.spanEncoder(for: handle, lane: .recall, now: fixedReferenceTime) != nil)
        }
    }
}
