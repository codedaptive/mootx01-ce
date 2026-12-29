import CorpusKit
import Foundation
import GeniusLocusKitTestSupport
import LocusKit
import Testing
@testable import GeniusLocusKit

extension StandingSignalsTests {
    private static let calmT = Date(timeIntervalSince1970: 1_800_000_000)

    private func calmEstate(_ owner: String) async throws -> (GeniusLocusKit, EstateHandle) {
        let (kit, handle, _, _) = try await makeKit(owner: owner)
        try await kit.provisionEmbeddingProvider(GeniusLocusKit.encoderProviderID, for: handle)
        for i in 0..<3 { try await captureDrawer(kit, handle, tag: "calm-\(i)") }
        await kit.registerSpanEncoder(ScriptedSpanEncoder(failure: .inferenceFailed("calm")), for: handle)
        await kit.setEncoderComputeUnits(EncoderComputeUnits(compute: .gpu, bulk: .gpu))
        await kit.setTestEncoderBatchRead { _ in 8 }
        return (kit, handle)
    }

    private func at(_ seconds: TimeInterval) -> Date { Self.calmT.addingTimeInterval(seconds) }

    private func pending(_ kit: GeniusLocusKit, _ handle: EstateHandle) async throws -> Int {
        let (queue, _) = try await kit.ensureDreamingQueue(for: handle)
        return try await queue.pendingCount(stream: DutyKind.spanEncode.streamID)
    }

    @Test("rule 1: after a pass that paid nothing, the queue builds only after a write")
    func rule1ChangeGatedQueue() async throws {
        let (kit, handle) = try await calmEstate("calm-rule-1")
        #expect(try await kit.enqueueDuty(.spanEncode, in: handle, now: at(0)))
        let pass = try await kit.drainDuty(.spanEncode, in: handle, now: at(0))
        #expect([pass.jobsRun, pass.unitsPaid] == [1, 0] as [Int])
        #expect(pass.remainingDebt == 3)
        #expect(try await kit.enqueueDuty(.spanEncode, in: handle, now: at(1)) == false)
        _ = try await kit.capture(handle, CaptureFrame(content: "calm write", channel: .typed, room: "sig-test-room",
            latticeAnchor: .udc("000"), addedBy: "sig-test", embeddingModelID: "test-model-v1"), now: at(2))
        #expect(try await kit.enqueueDuty(.spanEncode, in: handle, now: at(3)))
        try await kit.close(handle)
    }

    @Test("rule 2: a pass that pays nothing doubles its wait to the 1 h cap; a registration resets it")
    func rule2NoProgressBacksOff() async throws {
        let waits = (1...8).map { CalmSchedule.backoffWait(passes: $0) }
        #expect(waits == [60, 120, 240, 480, 960, 1920, 3600, 3600])

        let (kit, handle) = try await calmEstate("calm-rule-2")
        #expect(try await kit.enqueueDuty(.spanEncode, in: handle, now: at(0)))
        #expect(try await kit.drainDuty(.spanEncode, in: handle, now: at(0)).jobsRun == 1)
        #expect(try await kit.enqueueDuty(.spanEncode, in: handle, now: at(59)) == false)
        #expect(try await kit.enqueueDuty(.spanEncode, in: handle, now: at(60)))
        #expect(try await kit.drainDuty(.spanEncode, in: handle, now: at(60)).jobsRun == 1)
        #expect(try await kit.enqueueDuty(.spanEncode, in: handle, now: at(179)) == false)
        #expect(try await kit.enqueueDuty(.spanEncode, in: handle, now: at(180)))
        #expect(try await kit.drainDuty(.spanEncode, in: handle, now: at(180)).jobsRun == 1)
        #expect(try await kit.enqueueDuty(.spanEncode, in: handle, now: at(181)) == false)
        await kit.registerSpanEncoder(ScriptedSpanEncoder(failure: .inferenceFailed("again")), for: handle)
        #expect(try await kit.enqueueDuty(.spanEncode, in: handle, now: at(182)))
        try await kit.close(handle)
    }

    @Test("rule 3: a batch starts 30 s after the last foreground call, or after 10 min queued, never during one")
    func rule3IdleStart() async throws {
        let (kit, handle) = try await calmEstate("calm-rule-3-quiet")
        kit.foregroundGate.enter()
        kit.foregroundGate.leave(now: at(0))
        #expect(try await kit.enqueueDuty(.spanEncode, in: handle, now: at(0)))
        #expect(try await kit.drainDuty(.spanEncode, in: handle, now: at(29)).jobsRun == 0)
        #expect(try await pending(kit, handle) == 1)
        #expect(try await kit.drainDuty(.spanEncode, in: handle, now: at(30)).jobsRun == 1)
        try await kit.close(handle)

        let (waited, waitedHandle) = try await calmEstate("calm-rule-3-waited")
        #expect(try await waited.enqueueDuty(.spanEncode, in: waitedHandle, now: at(0)))
        waited.foregroundGate.enter()
        waited.foregroundGate.leave(now: at(595))
        #expect(try await waited.drainDuty(.spanEncode, in: waitedHandle, now: at(599)).jobsRun == 0)
        #expect(try await waited.drainDuty(.spanEncode, in: waitedHandle, now: at(600)).jobsRun == 1)
        try await waited.close(waitedHandle)

        let (busy, busyHandle) = try await calmEstate("calm-rule-3-busy")
        #expect(try await busy.enqueueDuty(.spanEncode, in: busyHandle, now: at(0)))
        busy.foregroundGate.enter()
        #expect(try await busy.drainDuty(.spanEncode, in: busyHandle, now: at(700)).jobsRun == 0)
        #expect(try await pending(busy, busyHandle) == 1)
        busy.foregroundGate.leave(now: at(700))
        try await busy.close(busyHandle)
    }

    @Test("rule 4: on an unchanged estate the queue answers without a count")
    func rule4NoCountOnUnchangedEstate() async throws {
        let (kit, handle) = try await calmEstate("calm-rule-4")
        #expect(try await kit.enqueueDuty(.spanEncode, in: handle, now: at(0)))
        #expect(try await kit.drainDuty(.spanEncode, in: handle, now: at(0)).jobsRun == 1)
        let before = try #require(await kit.dutyCensusByHandle[handle])
        #expect(try await kit.enqueueDuty(.spanEncode, in: handle, now: at(10)) == false)
        let after = try #require(await kit.dutyCensusByHandle[handle])
        #expect(after.readings[.spanEncode] == DutyCensusReading(count: 3, at: at(0)))
        #expect(after.cursor == before.cursor)
        #expect(after.dirty == before.dirty)
        try await kit.close(handle)
    }

    @Test("duty_pass_settles_calm", arguments: [
        (1, 1, false, false, true),
        (1, 0, false, false, true),
        (1, 0, true, false, false),
        (1, 1, true, false, true),
        (1, 0, false, true, false),
        (0, 0, false, false, false),
    ])
    func dutyPassSettlesCalmRows(row: (jobsRun: Int, unitsPaid: Int, yielding: Bool, gaveWay: Bool, settles: Bool)) {
        #expect(dutyPassSettlesCalm(jobsRun: row.jobsRun, unitsPaid: row.unitsPaid,
                                    yielding: row.yielding, gaveWay: row.gaveWay) == row.settles)
    }

    @Test("duty_pass_requeues", arguments: [
        (DutyKind.spanEncode, 0, false, 5, false, true, false),
        (DutyKind.spanEncode, 1, true, 5, false, false, true),
        (DutyKind.spanEncode, 1, true, 0, false, false, false),
        (DutyKind.spanEncode, 1, false, 5, false, false, false),
        (DutyKind.spanEncode, 1, true, 5, true, false, false),
        (DutyKind.spanEncode, 1, false, 5, true, true, true),
        (DutyKind.spanEncode, 1, true, 0, false, true, true),
        (DutyKind.rootRebuild, 1, false, 1, true, true, false),
        (DutyKind.rootRebuild, 1, false, 1, false, true, false),
        (DutyKind.roomTopics, 1, true, 3, true, true, true),
        (DutyKind.roomTopics, 1, false, 3, true, true, false),
        (DutyKind.retrainBasis, 1, true, 5, false, true, false),
    ])
    func dutyPassRequeuesRows(
        row: (kind: DutyKind, jobsRun: Int, advanced: Bool, remaining: Int, yielding: Bool, gaveWay: Bool, requeues: Bool)
    ) {
        #expect(dutyPassRequeues(kind: row.kind, jobsRun: row.jobsRun, advanced: row.advanced, remaining: row.remaining,
                                 yielding: row.yielding, gaveWay: row.gaveWay) == row.requeues)
    }
}
