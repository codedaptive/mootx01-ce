import Foundation
import Testing
import CorpusKit
import SynapseKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

// SpanEncoderDeadLaneTests: fatal span and fact encoding turns the lane off, and what a dead lane reports.

extension SpanEncoderDeadLaneTests {
    @Test func fatalSpanEncodingDuringDutyTurnsOffLane() async throws {
        let (kit, handle, _, _) = try await makeKit(owner: "dead-duty")
        _ = try await captureDrawer(kit, handle, tag: "duty-owed-one")
        _ = try await captureDrawer(kit, handle, tag: "duty-owed-two")
        let encoder = ScriptedSpanEncoder(failure: .modelDead("duty dead"))
        await kit.installSpanEncoderMaker { _, _, _, _ in encoder }
        await kit.setModelDirectoryResolver(DeadLaneDirectory())
        await kit.activateSpanEncoder(for: handle, seedIfAbsent: true)
        #expect(await kit.isSpanRerankRegistered(for: handle))
        _ = try await kit.runSpanEncodeBatch(handle: handle, now: Date(timeIntervalSince1970: 1_790_000_000))
        #expect(await encoder.batches.count == 1)
        #expect(await kit.spanEncoderLaneDeadCause(for: handle) != nil)
        #expect(await kit.isSpanRerankRegistered(for: handle) == false)
        try await kit.close(handle)
    }

    @Test func fatalFactVectorPassTurnsOffLane() async throws {
        let (kit, handle, estate, _) = try await makeKit(owner: "dead-fact-pass")
        _ = try await addKGFact(kit, handle, subject: "owed fact one")
        _ = try await addKGFact(kit, handle, subject: "owed fact two")
        let encoder = ScriptedSpanEncoder(failure: .modelDead("fact pass dead"))
        await kit.installSpanEncoderMaker { _, _, _, _ in encoder }
        await kit.setModelDirectoryResolver(DeadLaneDirectory())
        await kit.activateSpanEncoder(for: handle, seedIfAbsent: true)
        #expect(await kit.isSpanRerankRegistered(for: handle))
        _ = try await kit.encodeOwedFactVectors(handle, now: Date(timeIntervalSince1970: 1_790_000_000))
        #expect(await encoder.batches.count == 1)
        #expect(try await estate.countFactVectorDebt() == 2)
        #expect(await kit.spanEncoderLaneDeadCause(for: handle) != nil)
        #expect(await kit.isSpanRerankRegistered(for: handle) == false)
        try await kit.close(handle)
    }

    @Test func fatalInlineFactEncodingTurnsOffLane() async throws {
        let (kit, handle, estate, _) = try await makeKit(owner: "dead-inline")
        let encoder = ScriptedSpanEncoder(failure: .modelDead("inline dead"))
        await kit.installSpanEncoderMaker { _, _, _, _ in encoder }
        await kit.setModelDirectoryResolver(DeadLaneDirectory())
        await kit.activateSpanEncoder(for: handle, seedIfAbsent: true)
        #expect(await kit.isSpanRerankRegistered(for: handle))
        _ = try await addKGFact(kit, handle, subject: "dead lane fact")
        #expect(await encoder.batches.count == 1)
        #expect(try await estate.countFactVectorDebt() == 1)
        #expect(await kit.spanEncoderLaneDeadCause(for: handle) != nil)
        #expect(await kit.isSpanRerankRegistered(for: handle) == false)
        try await kit.close(handle)
    }

    @Test func deadLaneNearestPlacementsAndDrainDetail() async throws {
        let (kit, handle, _, _) = try await makeKit(owner: "dead-observables")
        await kit.installSpanEncoderMaker { spec, _, _, _ in
            ScriptedSpanEncoder(spec: spec)
        }
        await kit.setModelDirectoryResolver(DeadLaneDirectory())
        await kit.activateSpanEncoder(for: handle, seedIfAbsent: true)
        _ = try await addKGFact(kit, handle, subject: "quartz harbor")
        #expect(try await kit.factsNearest(handle, probe: .text("quartz"), limit: 5).count == 1)
        await kit.installSpanEncoderMaker { spec, _, _, _ in
            ScriptedSpanEncoder(spec: spec, failure: .modelDead("nearest dead"))
        }
        await kit.activateSpanEncoder(for: handle, seedIfAbsent: false)
        let encoder = try #require(await kit.registeredSpanEncoder(for: handle))
        await #expect(throws: EncoderError.modelDead("nearest dead")) { try await encoder.encodeQuery("kill") }
        let cause = try #require(await kit.spanEncoderLaneDeadCause(for: handle))
        #expect(try await kit.factsNearest(handle, probe: .text("quartz"), limit: 5).isEmpty)
        #expect(await kit.encoderPlacements(for: handle).filter { $0.kind == .span }.isEmpty)
        let detail = try #require(try await kit.drainStatuses(handle, now: Date(timeIntervalSince1970: 1_750_000_000)).first { $0.name == DrainStatus.spanEncodeName }?.detail)
        #expect(detail == "encoder off: \(cause)")
        try await kit.close(handle)
    }
}
