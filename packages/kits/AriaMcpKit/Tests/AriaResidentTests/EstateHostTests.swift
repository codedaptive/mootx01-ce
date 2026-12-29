// EstateHostTests.swift
//
// Tests of the per-estate host (EstateHost) and of the mount composition
// (admitMounts and runResidentDaemon). One host runs per estate, and the
// default estate's host is caller-owned. Every estate here is in memory and
// lives in one GeniusLocusKit. A test that covers a vector names it in its
// title, T1 to T10; T7 has no test in this suite. T2 (stop returns within 5 s
// while a worker sleeps on a one-hour cadence) measures a time against a
// bound, so it is in the validation target (Tests/Validation/
// AriaResidentValidationTests/EstateHostValidationTests.swift). T8 (a worker's
// claim runs to its end, uncancelled, when stop arrives) waits on a real
// sleep, so it is in the integration target (Tests/Integration/
// AriaResidentIntegrationTests/EstateHostTests.swift). The duty-state
// "starting" test waits on a real in-flight start, so it is in the integration
// target (Tests/Integration/AriaResidentIntegrationTests/
// EstateHostTests+DutyStateStarting.swift).
//
// Hosts in these tests never reach the platform governor pool:
// `makeHostConfig(_:)` (AriaResidentTestSupport) and `residentConfig()` set the
// pool locations to nil, which skips the pool reduce.
//
// The tests are split by behaviour into EstateHostTests+Lifecycle.swift,
// +DutyState, +MountAdmission and +ResidentDaemon; the shared harness is in
// EstateHostTests+Support.swift.
//
// One property is pinned beyond the vector text: a mount host never touches the
// kit's recall-settings install slot (T9).

import Foundation
import Testing
import AriaMCP
import AriaResidentTestSupport
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import ObserverSink
import IntellectusLib
@testable import AriaResident

@Suite("EstateHost lifecycle and mount composition", .serialized, .scratchDirectory)
struct EstateHostTests {

    @Test func topologySnapshotKeyIsTheUppercaseHyphenatedEstateID() throws {
        let estate = try #require(UUID(uuidString: "6ba7b810-9dad-11d1-80b4-00c04fd430c8"))
        let key = EstateHost.topologySnapshotKey(for: estate)

        #expect(key == "6BA7B810-9DAD-11D1-80B4-00C04FD430C8")
        #expect(key != estate.uuidString.lowercased())
    }

    @Test func topologySnapshotReaderUsesTheCanonicalEstateKey() async throws {
        let estate = try #require(UUID(uuidString: "6ba7b810-9dad-11d1-80b4-00c04fd430c8"))
        let lowercaseOnlyEstate = try #require(UUID(uuidString: "6ba7b810-9dad-11d1-80b4-00c04fd430c9"))
        let directory = ScratchDirectory.active.appendingPathComponent("topology-snapshot-key", isDirectory: true)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        let store = try StatsStore(url: directory.appendingPathComponent("stats.sqlite"))
        try await store.open()

        do {
            let payload = Data(#"{"structurePending":false,"nodes":[]}"#.utf8)
            let generatedAt = Date(timeIntervalSince1970: 1_700_000_000)
            // The stored key is a fixed vector, not derived from the helper under test.
            try await store.writeTopologySnapshot(
                estate: "6BA7B810-9DAD-11D1-80B4-00C04FD430C8",
                generatedAt: generatedAt, payload: payload, fingerprint: "canonical")
            let reader = EstateHost.topologySnapshotReader(store: store, estate: estate)
            #expect(await reader(nil) == payload)

            // A second estate has only a wrong-case row in the same real store.
            try await store.writeTopologySnapshot(
                estate: lowercaseOnlyEstate.uuidString.lowercased(),
                generatedAt: generatedAt, payload: payload, fingerprint: "wrong-case")
            let lowercaseOnlyReader = EstateHost.topologySnapshotReader(store: store, estate: lowercaseOnlyEstate)
            #expect(await lowercaseOnlyReader(nil) == nil)
        } catch {
            await store.close()
            throw error
        }
        await store.close()
    }

}
