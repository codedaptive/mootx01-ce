import CorpusKit
import Foundation
import GeniusLocusKitTestSupport
import LocusKit
import Testing
@testable import GeniusLocusKit

private final class SwitchResolver: ModelDirectoryResolving, @unchecked Sendable {
    private let lock = NSLock()
    private var answer: URL?
    private var asked = 0

    var requests: Int { lock.withLock { asked } }
    func place(_ directory: URL) { lock.withLock { answer = directory } }

    func encoderModelDirectory(for modelID: String) -> URL? {
        lock.withLock {
            asked += 1
            return answer
        }
    }
}

@Suite("Span-encode lane off: the debt is held, not queued, not drained", .scratchDirectory)
struct DutyLaneOffTests {
    private func frame(_ content: String) -> CaptureFrame {
        CaptureFrame(content: content, channel: .typed, room: "lane-off", latticeAnchor: .udc("000"),
                     addedBy: "duty-lane-off", embeddingModelID: "arctic-embed-s-w60")
    }

    @Test("a busy gate returns the held span debt without taking a count")
    func laneOffBusyGateKeepsHeldDebt() async throws {
        let kit = GeniusLocusKit()
        let url = scratchURL(prefix: "glk-lane-off-busy")
        let handle = try await kit.provision(newDatabase: try newEstateDatabase(at: url), storage: try sqliteStorageAt(url),
                                             owner: OwnerCredentials(ownerIdentifier: "duty-lane-off"),
                                             params: glkParams(estateName: "DutyLaneOffBusy"), now: fixedReferenceTime)
        try #require(await kit.registeredSpanEncoder(for: handle) == nil)
        _ = try await kit.capture(handle, frame("harbour ferry crossing"), now: fixedReferenceTime)
        let before = await kit.dutyCensusByHandle[handle]
        kit.foregroundGate.enter()
        let owed = try await kit.dutyDebt(.spanEncode, in: handle, now: fixedReferenceTime.addingTimeInterval(1))
        kit.foregroundGate.leave()
        #expect(owed == 0)
        let after = await kit.dutyCensusByHandle[handle]
        #expect(after?.counts == before?.counts)
        #expect(after?.readings == before?.readings)
        try await kit.close(handle)
    }

    @Test("installing a resolver activates only a non-dead lane", arguments: [false, true])
    func resolverInstallRetriesLaneOff(dead: Bool) async throws {
        let kit = GeniusLocusKit()
        await kit.setModelDirectoryResolver(SwitchResolver())
        await kit.installSpanEncoderMaker { spec, _, _, _ in ScriptedSpanEncoder(spec: spec) }
        let url = scratchURL(prefix: "glk-resolver-retry")
        let handle = try await kit.provision(newDatabase: try newEstateDatabase(at: url), storage: try sqliteStorageAt(url),
                                             owner: OwnerCredentials(ownerIdentifier: "resolver-retry"),
                                             params: glkParams(estateName: "ResolverRetry"), now: fixedReferenceTime)
        try #require(await kit.registeredSpanEncoder(for: handle) == nil)
        _ = try await kit.capture(handle, frame("harbour ferry crossing"), now: fixedReferenceTime)
        if dead {
            await kit.turnSpanEncoderLaneOff(for: handle, openGeneration: await kit.derivedRebuildGenerations[handle],
                                             spec: .floor, cause: "model crashed")
        }
        let resolver = SwitchResolver()
        resolver.place(URL(fileURLWithPath: "/models/lane-on", isDirectory: true))
        await kit.setModelDirectoryResolver(resolver)
        #expect(await kit.encoderLaneOffLines == 1)
        let status = try await kit.dutyDebtStatus(.spanEncode, in: handle, now: fixedReferenceTime)
        #expect(status.owed > 0)
        if dead {
            #expect(await kit.registeredSpanEncoder(for: handle) is DeadSpanEncoderLane)
            #expect(status.payable == 0)
            #expect(status.stopReason == "no encoder")
            #expect(resolver.requests == 0)
        } else {
            #expect(await kit.registeredSpanEncoder(for: handle) != nil)
            #expect(status.payable == status.owed)
            #expect(status.stopReason == nil)
        }
        try await kit.close(handle)
    }

    @Test("installing a maker after the model is placed activates a lane-off estate without reopen")
    func makerInstallRetriesLaneOff() async throws {
        let kit = GeniusLocusKit()
        let resolver = SwitchResolver()
        await kit.setModelDirectoryResolver(resolver)
        let url = scratchURL(prefix: "glk-maker-retry")
        let handle = try await kit.provision(newDatabase: try newEstateDatabase(at: url), storage: try sqliteStorageAt(url),
                                             owner: OwnerCredentials(ownerIdentifier: "maker-retry"),
                                             params: glkParams(estateName: "MakerRetry"), now: fixedReferenceTime)
        try #require(await kit.registeredSpanEncoder(for: handle) == nil)
        _ = try await kit.capture(handle, frame("harbour ferry crossing"), now: fixedReferenceTime)
        resolver.place(URL(fileURLWithPath: "/models/lane-on", isDirectory: true))
        try #require(await kit.registeredSpanEncoder(for: handle) == nil)
        await kit.installSpanEncoderMaker { spec, _, _, _ in ScriptedSpanEncoder(spec: spec) }
        #expect(await kit.registeredSpanEncoder(for: handle) != nil)
        #expect(await kit.encoderLaneOffLines == 1)
        #expect(try await kit.dutyDebtStatus(.spanEncode, in: handle, now: fixedReferenceTime).stopReason == nil)
        try await kit.close(handle)
    }

    @Test("no span encoder: debt held, enqueue false, drain idle, status unpayable; activation turns the lane on")
    func laneOffHoldsTheDebt() async throws {
        let kit = GeniusLocusKit()
        let resolver = SwitchResolver()
        await kit.setModelDirectoryResolver(resolver)
        await kit.installSpanEncoderMaker { spec, _, _, _ in ScriptedSpanEncoder(spec: spec) }
        let url = scratchURL(prefix: "glk-duty-lane-off")
        let handle = try await kit.provision(newDatabase: try newEstateDatabase(at: url), storage: try sqliteStorageAt(url),
                                             owner: OwnerCredentials(ownerIdentifier: "duty-lane-off"),
                                             params: glkParams(estateName: "DutyLaneOff"), now: fixedReferenceTime)
        try #require(await kit.registeredSpanEncoder(for: handle) == nil)
        let asked = resolver.requests
        let t1 = fixedReferenceTime.addingTimeInterval(1)
        _ = try await kit.capture(handle, frame("harbour ferry crossing"), now: t1)
        _ = try await kit.capture(handle, frame("lantern orchard path"), now: t1)
        let owed = try await kit.dutyDebt(.spanEncode, in: handle, now: t1)
        #expect(owed >= 2)
        let firstStatuses = try await kit.drainStatuses(handle, now: t1)
        let spanPending = try #require(firstStatuses.first { $0.name == DrainStatus.spanEncodeName }?.pending)
        let factPending = try #require(firstStatuses.first { $0.name == DrainStatus.factVectorsName }?.pending)
        #expect(spanPending >= 2)
        #expect(factPending == 0)

        let t2 = t1.addingTimeInterval(1)
        _ = try await kit.capture(handle, frame("tide table at dawn"), now: t2)
        #expect(try await kit.dutyDebt(.spanEncode, in: handle, now: t2) == owed)
        let heldStatuses = try await kit.drainStatuses(handle, now: t2)
        #expect(heldStatuses.first { $0.name == DrainStatus.spanEncodeName }?.pending == spanPending)
        #expect(heldStatuses.first { $0.name == DrainStatus.factVectorsName }?.pending == factPending)
        for seconds in [0.0, 30.0, 60.0, 90.0] {
            let tick = t2.addingTimeInterval(seconds)
            #expect(try await kit.enqueueDuty(.spanEncode, in: handle, now: tick) == false)
            let report = try await kit.drainDuty(.spanEncode, in: handle, now: tick)
            #expect([report.jobsRun, report.unitsPaid, report.remainingDebt] == [0, 0, owed] as [Int])
            #expect(report.leaseHeld == false)
            #expect(resolver.requests == asked)
        }
        #expect(await kit.encoderLaneOffLines == 1)
        #expect(try await kit.dutyDebtStatus(.spanEncode, in: handle, now: t2)
            == DutyDebtStatus(owed: owed, payable: 0, stopReason: "no encoder"))

        resolver.place(URL(fileURLWithPath: "/models/lane-on", isDirectory: true))
        await kit.activateSpanEncoderIfProvisioned(for: handle, seedIfAbsent: false)
        let encoder = try #require(await kit.registeredSpanEncoder(for: handle))
        let recounted = try await kit.dutyDebt(.spanEncode, in: handle, now: t2)
        #expect(recounted > owed)
        let activeStatuses = try await kit.drainStatuses(handle, now: t2)
        #expect(try #require(activeStatuses.first { $0.name == DrainStatus.spanEncodeName }?.pending) > spanPending)
        #expect(try await kit.enqueueDuty(.spanEncode, in: handle, now: t2))
        let paid = try await kit.drainDuty(.spanEncode, in: handle, now: t2)
        #expect(paid.unitsPaid > 0)
        #expect(paid.remainingDebt < recounted)

        await kit.turnSpanEncoderLaneOff(for: handle, openGeneration: await kit.derivedRebuildGenerations[handle],
                                         spec: encoder.spec, cause: "model crashed")
        #expect(try await kit.dutyDebtStatus(.spanEncode, in: handle, now: t2)
            == DutyDebtStatus(owed: paid.remainingDebt, payable: 0, stopReason: "no encoder"))
        try await kit.close(handle)
    }
}
