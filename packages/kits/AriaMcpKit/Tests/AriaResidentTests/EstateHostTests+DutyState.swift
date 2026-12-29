// EstateHostTests+DutyState.swift: start failure, duty state, status and the resident roster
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

    // MARK: - Start failure

    @Test("A host whose marker cannot be written closes its host-owned estate",
          .timeLimit(.minutes(1)))
    func startFailureClosesHostOwnedEstate() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openHostEstate(in: kit)
        let url = missingDirectoryMarkerURL()
        let host = EstateHost(kit: kit, handle: handle,
                              config: makeHostConfig(.host, marker: EstatePIDMarker(url: url, contents: "4242\n")))

        await expectRefusedAsync(.markerWriteFailed(path: url.path)) {
            try await host.start()
        }
        let open = try await isOpen(kit, handle)
        #expect(!open, "a failed start must close the host-owned estate")
    }

    @Test("A host whose start failed refuses a second start as stopped",
          .timeLimit(.minutes(1)))
    func startFailureRefusesRestart() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openHostEstate(in: kit)
        let url = missingDirectoryMarkerURL()
        let host = EstateHost(kit: kit, handle: handle,
                              config: makeHostConfig(.host, marker: EstatePIDMarker(url: url, contents: "4242\n")))

        await expectRefusedAsync(.markerWriteFailed(path: url.path)) {
            try await host.start()
        }
        await expectRefusedAsync(.stopped) {
            try await host.start()
        }
    }

    // MARK: - Duty state

    @Test("EstateHost duty state runs notStarted, running, stopped",
          .timeLimit(.minutes(1)))
    func dutyStateRunsNotStartedRunningStopped() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openHostEstate(in: kit)
        let host = EstateHost(kit: kit, handle: handle, config: makeHostConfig(.caller))
        // The duty state is nonisolated, so the admin listing reads it without
        // awaiting the host.
        #expect(host.dutyState == .notStarted)
        try await host.start()
        #expect(host.dutyState == .running)
        _ = await host.stop()
        #expect(host.dutyState == .stopped)
    }

    @Test("EstateHost duty state is stopped after a failed start",
          .timeLimit(.minutes(1)))
    func dutyStateStoppedAfterFailedStart() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openHostEstate(in: kit)
        let url = missingDirectoryMarkerURL()
        let host = EstateHost(kit: kit, handle: handle,
                              config: makeHostConfig(.host, marker: EstatePIDMarker(url: url, contents: "4242\n")))
        #expect(host.dutyState == .notStarted)

        await expectRefusedAsync(.markerWriteFailed(path: url.path)) {
            try await host.start()
        }
        // A failed start stops the host, so the listing reports stopped, not running.
        #expect(host.dutyState == .stopped)
    }

    @Test("EstateHost status names its estate and reads the live duty state",
          .timeLimit(.minutes(1)))
    func statusReadsLiveDutyState() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openHostEstate(in: kit)
        let host = EstateHost(kit: kit, handle: handle, config: makeHostConfig(.caller))
        // The daemon builds the status once and hands it to the server, which reads
        // it on every listing. The status must follow starts and stops rather than
        // capture the duty state at the moment it was built.
        let status = host.status
        #expect(status.handle == handle)
        #expect(status.dutyState == .notStarted)
        try await host.start()
        #expect(status.dutyState == .running)
        _ = await host.stop()
        #expect(status.dutyState == .stopped)
    }

    @Test("resident roster lists the default host first, then each mount host in order",
          .timeLimit(.minutes(1)))
    func residentRosterListsDefaultThenMountsInOrder() async throws {
        let kit = GeniusLocusKit()
        let defaultHandle = try await openHostEstate(in: kit)
        let firstMount = try await openHostEstate(in: kit)
        let secondMount = try await openHostEstate(in: kit)
        let defaultHost = EstateHost(kit: kit, handle: defaultHandle, config: makeHostConfig(.caller))
        let mountHosts = [
            EstateHost(kit: kit, handle: firstMount, config: makeHostConfig(.host)),
            EstateHost(kit: kit, handle: secondMount, config: makeHostConfig(.host)),
        ]
        let roster = AriaResident.residentRoster(defaultHost: defaultHost, mountHosts: mountHosts)
        // Three hosts give three entries. A roster that drops the mounts, or
        // puts one ahead of the default, fails on the UUID order below.
        #expect(roster.map { $0.handle.estateUUID }
            == [defaultHandle.estateUUID, firstMount.estateUUID, secondMount.estateUUID])
        // Nothing is started, so every host reads notStarted through its status.
        #expect(roster.map { $0.dutyState } == [.notStarted, .notStarted, .notStarted])
    }

    @Test("resident roster with no mounts lists only the default host",
          .timeLimit(.minutes(1)))
    func residentRosterWithoutMountsListsOnlyDefault() async throws {
        let kit = GeniusLocusKit()
        let defaultHandle = try await openHostEstate(in: kit)
        let defaultHost = EstateHost(kit: kit, handle: defaultHandle, config: makeHostConfig(.caller))
        let roster = AriaResident.residentRoster(defaultHost: defaultHost, mountHosts: [])
        #expect(roster.map { $0.handle.estateUUID } == [defaultHandle.estateUUID])
    }

}
