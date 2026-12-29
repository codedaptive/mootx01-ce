import Foundation
import Testing
import CorpusKit
import SynapseKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

// SpanEncoderDeadLaneTests: the suite, and fatal and transient recall- and bulk-lane loads.

@Suite struct SpanEncoderDeadLaneTests {
    @Test(arguments: [EncoderError.modelDead("load dead")])
    func fatalLoadTurnsLaneOffAndPreventsReload(error: EncoderError) async throws {
        let kit = GeniusLocusKit()
        let handle = try await kit.openFakeEstate(spec: .floor)
        await kit.setTestEncoderEnvironment([:])
        await kit.setTestEncoderBatchRead { _ in 8 }
        let resolver = DeadLaneDirectory()
        let builds = DeadLaneBuilds()
        await kit.installSpanEncoderMaker { _, _, _, _ in try await builds.fail(error) }
        await kit.setModelDirectoryResolver(resolver)
        await kit.activateSpanEncoder(for: handle, seedIfAbsent: false)
        #expect(await builds.count == 1)
        #expect(resolver.count == 1)
        #expect(await kit.registeredSpanEncoder(for: handle) is DeadSpanEncoderLane)
        #expect(await kit.spanEncoder(for: handle, lane: .recall, now: fixedReferenceTime) == nil)
        #expect(await kit.spanEncoder(for: handle, lane: .bulk, now: fixedReferenceTime) == nil)
        #expect(await kit.encoderPlacements(for: handle).filter { $0.kind == .span }.isEmpty)
        await kit.installSpanEncoderMaker { spec, _, _, _ in await builds.make(spec) }
        await kit.activateSpanEncoder(for: handle, seedIfAbsent: false)
        #expect(await builds.count == 1)
        #expect(resolver.count == 1)
    }

    @Test func nonFatalLoadRemainsRetryable() async throws {
        let kit = GeniusLocusKit()
        let handle = try await kit.openFakeEstate(spec: .floor)
        await kit.setTestEncoderEnvironment([:])
        await kit.setTestEncoderBatchRead { _ in 8 }
        let builds = DeadLaneBuilds()
        await kit.installSpanEncoderMaker { _, _, _, _ in try await builds.fail(.loadFailed("temporary")) }
        await kit.setModelDirectoryResolver(DeadLaneDirectory())
        await kit.activateSpanEncoder(for: handle, seedIfAbsent: false)
        #expect(await kit.registeredSpanEncoder(for: handle) == nil)
        #expect(await kit.spanEncoderLaneDeadCause(for: handle) == nil)
        await kit.installSpanEncoderMaker { spec, _, _, _ in await builds.make(spec) }
        await kit.activateSpanEncoder(for: handle, seedIfAbsent: false)
        #expect(await builds.count == 2)
        #expect(await kit.registeredSpanEncoder(for: handle) != nil)
    }

    @Test(arguments: [EncoderError.modelDead("bulk dead")])
    func fatalBulkLoadTurnsBothLanesOff(error: EncoderError) async throws {
        let kit = GeniusLocusKit()
        let handle = try await kit.openFakeEstate(spec: .floor)
        await kit.setTestEncoderEnvironment([:])
        await kit.setTestEncoderBatchRead { _ in 8 }
        await kit.setEncoderComputeUnits(EncoderComputeUnits(compute: .gpu, bulk: .cpu))
        await kit.installSpanEncoderMaker { spec, _, _, _ in ScriptedSpanEncoder(spec: spec) }
        await kit.setModelDirectoryResolver(DeadLaneDirectory())
        await kit.activateSpanEncoder(for: handle, seedIfAbsent: false)
        await kit.installSpanEncoderMaker { _, _, _, _ in throw error }
        #expect(await kit.spanEncoder(for: handle, lane: .bulk, now: fixedReferenceTime) == nil)
        #expect(await kit.spanEncoderLaneDeadCause(for: handle) == "bulk lane load model dead (bulk dead)")
        #expect(await kit.spanEncoder(for: handle, lane: .recall, now: fixedReferenceTime) == nil)
    }

    @Test func nonFatalBulkLoadLeavesLaneLive() async throws {
        let kit = GeniusLocusKit()
        let handle = try await kit.openFakeEstate(spec: .floor)
        await kit.setTestEncoderEnvironment([:])
        await kit.setTestEncoderBatchRead { _ in 8 }
        await kit.setEncoderComputeUnits(EncoderComputeUnits(compute: .gpu, bulk: .cpu))
        await kit.installSpanEncoderMaker { spec, _, _, _ in ScriptedSpanEncoder(spec: spec) }
        await kit.setModelDirectoryResolver(DeadLaneDirectory())
        await kit.activateSpanEncoder(for: handle, seedIfAbsent: false)
        await kit.installSpanEncoderMaker { _, _, _, _ in throw EncoderError.engineRefused("transient") }
        #expect(await kit.spanEncoder(for: handle, lane: .bulk, now: fixedReferenceTime) == nil)
        #expect(await kit.spanEncoderLaneDeadCause(for: handle) == nil)
        #expect(await kit.spanEncoder(for: handle, lane: .recall, now: fixedReferenceTime) != nil)
    }
}
