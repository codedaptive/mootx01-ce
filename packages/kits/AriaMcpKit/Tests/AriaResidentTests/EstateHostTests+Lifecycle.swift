// EstateHostTests+Lifecycle.swift: T1 and T3 to T6 and T9: start, stop, close, marker, refusal, settings
// (see EstateHostTests.swift).

import Foundation
import Testing
import AriaMCP
import AriaResidentTestSupport
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaResident

extension EstateHostTests {

    // MARK: - T1 N hosts

    @Test("T1 three host-owned hosts in one kit start live and stop joined and closed",
          .timeLimit(.minutes(1)))
    func t1ThreeHostsStartAndStop() async throws {
        let kit = GeniusLocusKit()
        var handles: [EstateHandle] = []
        for _ in 0..<3 {
            handles.append(try await openHostEstate(in: kit))
        }
        let hosts = handles.map { EstateHost(kit: kit, handle: $0, config: makeHostConfig(.host)) }
        for host in hosts {
            try await host.start()
        }

        // "The count started" is the worker loops each host started, read before
        // stop. The report's workersJoined must equal it.
        var started: [Int] = []
        for host in hosts {
            let live = await host.liveWorkerCount
            #expect(live > 0)
            started.append(live)
        }

        var reports: [EstateHostStopReport] = []
        for host in hosts {
            reports.append(await host.stop())
        }
        for (index, report) in reports.enumerated() {
            #expect(report.liveWorkersAtClose == 0)
            #expect(report.workersJoined == started[index])
            #expect(report.closed)
            #expect(report.closeError == nil)
        }
    }

    // MARK: - T3 close after join

    @Test("T3 host-owned stop closes the estate after the workers joined",
          .timeLimit(.minutes(1)))
    func t3HostStopClosesAfterJoin() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openHostEstate(in: kit)
        let host = EstateHost(kit: kit, handle: handle, config: makeHostConfig(.host))
        try await host.start()

        let report = await host.stop()

        #expect(report.closed)
        #expect(report.closeError == nil)
        #expect(report.liveWorkersAtClose == 0)
        let stillOpen = try await isOpen(kit, handle)
        #expect(stillOpen == false)
    }

    @Test("T3 caller-owned stop leaves the estate open and reports closed false",
          .timeLimit(.minutes(1)))
    func t3CallerStopKeepsEstateOpen() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openHostEstate(in: kit)
        let host = EstateHost(kit: kit, handle: handle, config: makeHostConfig(.caller))
        try await host.start()

        let report = await host.stop()

        // The caller owns the estate, so no close is attempted and none can fail.
        #expect(report.closed == false)
        #expect(report.closeError == nil)
        #expect(report.liveWorkersAtClose == 0)
        let stillOpen = try await isOpen(kit, handle)
        #expect(stillOpen)
    }

    // MARK: - T4 marker

    @Test("T4 host start writes the marker with exact contents and stop removes it",
          .timeLimit(.minutes(1)))
    func t4MarkerWrittenAndRemoved() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openHostEstate(in: kit)
        let url = scratchURL("estate-host-marker", "pid")
        let contents = "4242\n\(handle.estateUUID.uuidString)\n"
        let marker = EstatePIDMarker(url: url, contents: contents)
        let host = EstateHost(kit: kit, handle: handle,
                              config: makeHostConfig(.host, marker: marker))

        try await host.start()
        #expect(FileManager.default.fileExists(atPath: url.path))
        let written = try String(contentsOf: url, encoding: .utf8)
        #expect(written == contents)

        let report = await host.stop()
        #expect(report.closed)
        #expect(FileManager.default.fileExists(atPath: url.path) == false)
    }

    @Test("T4 a host with no marker configured writes no file",
          .timeLimit(.minutes(1)))
    func t4NoMarkerNoFile() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openHostEstate(in: kit)
        let dir = ScratchDirectory.active
        let before = try entries(in: dir)
        let host = EstateHost(kit: kit, handle: handle, config: makeHostConfig(.host))

        try await host.start()
        _ = await host.stop()

        let after = try entries(in: dir)
        #expect(after == before)
    }

    @Test("T4 a caller-owned host never writes the marker, even when one is configured",
          .timeLimit(.minutes(1)))
    func t4CallerNeverWrites() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openHostEstate(in: kit)
        let url = scratchURL("estate-host-caller", "pid")
        let marker = EstatePIDMarker(url: url, contents: "owned by the app\n")
        let host = EstateHost(kit: kit, handle: handle,
                              config: makeHostConfig(.caller, marker: marker))

        try await host.start()
        #expect(FileManager.default.fileExists(atPath: url.path) == false)

        let report = await host.stop()
        #expect(report.closed == false)
        #expect(FileManager.default.fileExists(atPath: url.path) == false)
    }

    // MARK: - T5 refused

    @Test("T5 a v2 call names a mounted estate exactly as it names an unknown estate",
          .timeLimit(.minutes(1)))
    func t5MountedEstateRefusedLikeUnknown() async throws {
        let kit = GeniusLocusKit()
        let defaultHandle = try await openHostEstate(in: kit)
        let mounted = try await openHostEstate(in: kit)
        let host = EstateHost(kit: kit, handle: mounted, config: makeHostConfig(.host))
        try await host.start()
        let dispatcher = makeDispatcher(kit, defaultHandle)

        // Positive control: the same call shape, aimed at the default estate,
        // is not refused. Without it, two refusals for some unrelated reason
        // would match and prove nothing.
        let control = try await searchReply(dispatcher, estateID: defaultHandle.estateUUID)
        #expect(control.isRefusal == false)

        // The mounted estate is open in the kit, yet the dispatcher must refuse
        // it as if it did not exist.
        let mountedOpen = try await isOpen(kit, mounted)
        #expect(mountedOpen)
        let mountedReply = try await searchReply(dispatcher, estateID: mounted.estateUUID)
        let unknownReply = try await searchReply(dispatcher, estateID: UUID())

        #expect(unknownReply.isRefusal)
        #expect(mountedReply.isRefusal)
        #expect(mountedReply == unknownReply)

        _ = await host.stop()
    }

    // MARK: - T6 idempotent

    @Test("T6 second start changes nothing, second stop repeats the first report, start after stop throws",
          .timeLimit(.minutes(1)))
    func t6Idempotent() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openHostEstate(in: kit)
        let host = EstateHost(kit: kit, handle: handle, config: makeHostConfig(.host))

        try await host.start()
        let liveAfterFirstStart = await host.liveWorkerCount
        try await host.start()
        let liveAfterSecondStart = await host.liveWorkerCount
        #expect(liveAfterFirstStart > 0)
        #expect(liveAfterSecondStart == liveAfterFirstStart)

        let first = await host.stop()
        let second = await host.stop()
        #expect(second == first)
        #expect(first.closed)
        #expect(first.closeError == nil)

        // One close. A repeated close on the already-closed handle would fail,
        // so the estate being closed and the report having no error both show
        // that the second stop did not close again.
        let stillOpen = try await isOpen(kit, handle)
        #expect(stillOpen == false)

        await expectRefusedAsync(.stopped) { try await host.start() }
    }

    // MARK: - T9 settings untouched

    @Test("T9 mount host start and stop leave the default's recall settings unchanged",
          .timeLimit(.minutes(1)))
    func t9MountLeavesDefaultSettings() async throws {
        let kit = GeniusLocusKit()
        let defaultHandle = try await openHostEstate(in: kit)
        let mountHandle = try await openHostEstate(in: kit)
        let now = Date(timeIntervalSince1970: 1_700_000_000)

        // The default estate's effort is high.
        try await kit.installRecallSettings(for: defaultHandle)
        _ = try await kit.setRecallEffort(.high, now: now)

        // The mount's effort differs. Writing it moves the install slot to the
        // mount, so the default is installed again afterwards.
        try await kit.installRecallSettings(for: mountHandle)
        _ = try await kit.setRecallEffort(.ultra, now: now)
        try await kit.installRecallSettings(for: defaultHandle)
        let beforeSettings = await kit.recallSettings
        #expect(beforeSettings.effort == .high)

        let host = EstateHost(kit: kit, handle: mountHandle, config: makeHostConfig(.host))
        try await host.start()
        _ = await host.stop()

        // A host that installed its own estate would leave the slot pointing at
        // the mount, and the persisted read would return ultra.
        let afterSettings = await kit.recallSettings
        #expect(afterSettings.effort == .high)
        let persisted = try await kit.persistedRecallSettings()
        #expect(persisted?.effort == .high)
    }

}
