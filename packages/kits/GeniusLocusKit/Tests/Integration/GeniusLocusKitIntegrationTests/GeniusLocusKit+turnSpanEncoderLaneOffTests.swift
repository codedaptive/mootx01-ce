import Foundation
import Testing
import CorpusKit
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

private extension GeniusLocusKit {
    func putBulk(_ encoder: any SpanEncoder, for handle: EstateHandle) {
        bulkSpanEncoders[handle] = .loaded(encoder)
    }
    func hasBulkSlot(_ handle: EstateHandle) -> Bool { bulkSpanEncoders[handle] != nil }
}

@Suite struct TurnSpanEncoderLaneOffTests {
    @Test func turningOffRegistersCauseAndDropsBulk() async throws {
        let kit = GeniusLocusKit()
        let handle = try await kit.openFakeEstate(spec: .floor)
        await kit.putBulk(ScriptedSpanEncoder(), for: handle)
        let generation = await kit.derivedRebuildGenerations[handle]
        await kit.turnSpanEncoderLaneOff(for: handle, openGeneration: generation, spec: .floor, cause: "first")
        #expect(await kit.registeredSpanEncoder(for: handle) is DeadSpanEncoderLane)
        #expect(await kit.spanEncoderLaneDeadCause(for: handle) == "first")
        #expect(await kit.hasBulkSlot(handle) == false)
    }

    @Test func turningOffClosedHandleDoesNothing() async throws {
        let kit = GeniusLocusKit()
        let handle = try await kit.openFakeEstate(spec: .floor)
        let generation = await kit.derivedRebuildGenerations[handle]
        await kit.putBulk(ScriptedSpanEncoder(), for: handle)
        await kit.fakeClose(handle)
        await kit.turnSpanEncoderLaneOff(for: handle, openGeneration: generation, spec: .floor, cause: "closed")
        #expect(await kit.registeredSpanEncoder(for: handle) == nil)
        #expect(await kit.hasBulkSlot(handle))
    }

    @Test func turningOffStaleGenerationDoesNothing() async throws {
        let kit = GeniusLocusKit()
        let handle = try await kit.openFakeEstate(spec: .floor)
        let generation = await kit.derivedRebuildGenerations[handle]
        await kit.putBulk(ScriptedSpanEncoder(), for: handle)
        await kit.fakeLaterOpen(handle)
        await kit.turnSpanEncoderLaneOff(for: handle, openGeneration: generation, spec: .floor, cause: "stale")
        #expect(await kit.registeredSpanEncoder(for: handle) == nil)
        #expect(await kit.hasBulkSlot(handle))
    }

    @Test func turningOffTwiceKeepsFirstCause() async throws {
        let kit = GeniusLocusKit()
        let handle = try await kit.openFakeEstate(spec: .floor)
        let generation = await kit.derivedRebuildGenerations[handle]
        await kit.turnSpanEncoderLaneOff(for: handle, openGeneration: generation, spec: .floor, cause: "first")
        await kit.turnSpanEncoderLaneOff(for: handle, openGeneration: generation, spec: .floor, cause: "second")
        #expect(await kit.spanEncoderLaneDeadCause(for: handle) == "first")
    }

}
