// HTTPServerTests: GET /api/admin/estates lists the default estate first, then the
// registered and rostered estates, with each one's duty state.

import Testing
import Foundation
@testable import AriaMCP

extension HTTPServerTests {

    // MARK: - admin estates duty state

    /// V7 (Swift half): `EstateDutyState` has exactly the fixture's `dutyStates`
    /// words, in the fixture's order.
    @Test func estateDutyStateVocabularyMatchesFixtureInOrder() throws {
        let shape = try adminEstatesShape()
        let fixtureWords = try #require(shape["dutyStates"] as? [String])
        #expect(EstateDutyState.allCases.map(\.rawValue) == fixtureWords)
    }

    /// V1: with no roster, the default estate is listed first and a registered
    /// in-memory extra follows. Both are `unhosted`, and every entry has exactly
    /// the fixture's keys and vocabulary values.
    @Test func adminEstatesNoRosterListsDefaultThenRegisteredExtraAsUnhosted() async throws {
        let (kit, defaultHandle) = try await makeKitAndHandle()
        let extra = try await openAdminEstate(on: kit)
        let dispatcher = adminEstatesDispatcher(kit: kit, handle: defaultHandle, registering: [extra])
        let (port, stop) = try startServing(dispatcher)
        defer { stop() }

        let vocab = try AdminEstatesVocabulary(shape: adminEstatesShape())
        let hosted = try adminEstates(port: port)
        try #require(hosted.count == 2,
                     "default plus one registered extra must list 2 entries; got \(hosted.count)")

        #expect(hosted[0]["estateUUID"] as? String == defaultHandle.estateUUID.uuidString)
        #expect(hosted[1]["estateUUID"] as? String == extra.estateUUID.uuidString)
        for entry in hosted {
            expectWellFormedAdminEntry(entry, vocab)
            #expect(entry["dutyState"] as? String == "unhosted")
            #expect(entry["backend"] as? String == "InMemory")
            #expect(entry["mountState"] as? String == "mounted")
        }
        #expect(hosted[0]["estateName"] as? String == defaultHandle.estateName)
        #expect(hosted[1]["estateName"] as? String == extra.estateName)
    }

    /// V2: a default host and a transient mount host are both running. Both
    /// estates are listed, default first, as `running` and `mounted`. The mount
    /// reports the InMemory backend.
    @Test func adminEstatesRosteredDefaultAndMountBothRunningAndMounted() async throws {
        let (kit, defaultHandle) = try await makeKitAndHandle()
        let mount = try await openAdminEstate(on: kit)
        let dispatcher = adminEstatesDispatcher(kit: kit, handle: defaultHandle)
        let (port, stop) = try startServingHosted(dispatcher, estateHosts: [
            EstateHostStatus(handle: defaultHandle, dutyState: { .running }),
            EstateHostStatus(handle: mount, dutyState: { .running }),
        ])
        defer { stop() }

        let vocab = try AdminEstatesVocabulary(shape: adminEstatesShape())
        let hosted = try adminEstates(port: port)
        try #require(hosted.count == 2,
                     "default plus rostered mount must list 2 entries; got \(hosted.count)")

        #expect(hosted[0]["estateUUID"] as? String == defaultHandle.estateUUID.uuidString)
        #expect(hosted[1]["estateUUID"] as? String == mount.estateUUID.uuidString)
        for entry in hosted {
            expectWellFormedAdminEntry(entry, vocab)
            #expect(entry["dutyState"] as? String == "running")
            #expect(entry["mountState"] as? String == "mounted")
            #expect(entry["backend"] as? String == "InMemory")
        }
        #expect(hosted[0]["estateName"] as? String == defaultHandle.estateName)
        #expect(hosted[1]["estateName"] as? String == mount.estateName)
    }

    /// V3: the mount host stops and its estate is closed in the kit. The mount
    /// stays listed with backend `closed`, mountState `closed` and dutyState
    /// `stopped`. The default stays `running` and `mounted`. The listing is
    /// first checked while the mount is still open, as in V2.
    @Test func adminEstatesClosedRosteredMountStaysListedAsClosedAndStopped() async throws {
        let (kit, defaultHandle) = try await makeKitAndHandle()
        let mount = try await openAdminEstate(on: kit)
        let mountDuty = DutyStateCell(.running)
        let dispatcher = adminEstatesDispatcher(kit: kit, handle: defaultHandle)
        let (port, stop) = try startServingHosted(dispatcher, estateHosts: [
            EstateHostStatus(handle: defaultHandle, dutyState: { .running }),
            EstateHostStatus(handle: mount, dutyState: { mountDuty.current }),
        ])
        defer { stop() }

        let vocab = try AdminEstatesVocabulary(shape: adminEstatesShape())

        // Before the stop: the mount is open and running, as in V2.
        let live = try adminEstates(port: port)
        try #require(live.count == 2, "expected 2 entries while the mount is open; got \(live.count)")
        #expect(live[1]["dutyState"] as? String == "running")
        #expect(live[1]["mountState"] as? String == "mounted")
        #expect(live[1]["backend"] as? String == "InMemory")

        // The mount host stops and closes its estate.
        mountDuty.set(.stopped)
        try await kit.close(mount)

        let closed = try adminEstates(port: port)
        try #require(closed.count == 2,
                     "a closed rostered mount must stay listed; got \(closed.count) entries")
        for entry in closed { expectWellFormedAdminEntry(entry, vocab) }

        #expect(closed[0]["estateUUID"] as? String == defaultHandle.estateUUID.uuidString)
        #expect(closed[0]["dutyState"] as? String == "running")
        #expect(closed[0]["mountState"] as? String == "mounted")
        #expect(closed[0]["backend"] as? String == "InMemory")

        #expect(closed[1]["estateUUID"] as? String == mount.estateUUID.uuidString)
        #expect(closed[1]["estateName"] as? String == mount.estateName)
        #expect(closed[1]["backend"] as? String == vocab.closedBackend)
        #expect(closed[1]["mountState"] as? String == vocab.closedMountState)
        #expect(closed[1]["dutyState"] as? String == "stopped")
    }

    /// V4: the default host is running and the mount host was never started. The
    /// dutyStates are `running` then `notStarted`. The mount is open, so it
    /// reports `mounted`.
    @Test func adminEstatesNeverStartedRosteredMountReadsNotStartedAndMounted() async throws {
        let (kit, defaultHandle) = try await makeKitAndHandle()
        let mount = try await openAdminEstate(on: kit)
        let dispatcher = adminEstatesDispatcher(kit: kit, handle: defaultHandle)
        let (port, stop) = try startServingHosted(dispatcher, estateHosts: [
            EstateHostStatus(handle: defaultHandle, dutyState: { .running }),
            EstateHostStatus(handle: mount, dutyState: { .notStarted }),
        ])
        defer { stop() }

        let vocab = try AdminEstatesVocabulary(shape: adminEstatesShape())
        let hosted = try adminEstates(port: port)
        try #require(hosted.count == 2,
                     "default plus rostered mount must list 2 entries; got \(hosted.count)")
        for entry in hosted { expectWellFormedAdminEntry(entry, vocab) }

        #expect(hosted[0]["estateUUID"] as? String == defaultHandle.estateUUID.uuidString)
        #expect(hosted[0]["dutyState"] as? String == "running")
        #expect(hosted[1]["estateUUID"] as? String == mount.estateUUID.uuidString)
        #expect(hosted[1]["dutyState"] as? String == "notStarted")
        #expect(hosted[1]["mountState"] as? String == "mounted")
        #expect(hosted[1]["backend"] as? String == "InMemory")
    }

    /// V5 (no roster): an estate that is open in the kit but neither registered
    /// nor rostered is not listed. The listing is the default alone.
    @Test func adminEstatesOmitsOpenEstateThatIsNeitherRegisteredNorRostered() async throws {
        let (kit, defaultHandle) = try await makeKitAndHandle()
        _ = try await openAdminEstate(on: kit)
        let dispatcher = adminEstatesDispatcher(kit: kit, handle: defaultHandle)
        let (port, stop) = try startServing(dispatcher)
        defer { stop() }

        let hosted = try adminEstates(port: port)
        #expect(hosted.count == 1, "a stray open estate must not be listed; got \(hosted.count) entries")
        #expect(hosted.first?["estateUUID"] as? String == defaultHandle.estateUUID.uuidString)
    }

    /// V5 (roster of the default only): the same stray open estate stays unlisted
    /// when the roster names only the default. The default is `running`.
    @Test func adminEstatesRosterOfDefaultOnlyOmitsOpenStrayEstate() async throws {
        let (kit, defaultHandle) = try await makeKitAndHandle()
        _ = try await openAdminEstate(on: kit)
        let dispatcher = adminEstatesDispatcher(kit: kit, handle: defaultHandle)
        let (port, stop) = try startServingHosted(dispatcher, estateHosts: [
            EstateHostStatus(handle: defaultHandle, dutyState: { .running }),
        ])
        defer { stop() }

        let hosted = try adminEstates(port: port)
        #expect(hosted.count == 1, "a stray open estate must not be listed; got \(hosted.count) entries")
        #expect(hosted.first?["estateUUID"] as? String == defaultHandle.estateUUID.uuidString)
        #expect(hosted.first?["dutyState"] as? String == "running")
    }

    /// V8: a registered extra whose UUID text sorts before the default's is still
    /// listed after the default. The default must stay first whatever the sort order.
    @Test func adminEstatesDefaultStaysFirstWhenRegisteredExtraSortsBeforeIt() async throws {
        let (kit, firstHandle) = try await makeKitAndHandle()
        let secondHandle = try await openAdminEstate(on: kit)
        // LocusKit mints both UUIDs, so choose the roles from the handles rather
        // than naming either estate as the default in advance. The estate with the
        // greater UUID text becomes the default, which makes the extra sort first.
        let (defaultHandle, extra) = firstHandle.estateUUID.uuidString > secondHandle.estateUUID.uuidString
            ? (firstHandle, secondHandle)
            : (secondHandle, firstHandle)
        try #require(extra.estateUUID.uuidString < defaultHandle.estateUUID.uuidString,
                     "precondition: the registered extra must sort before the default")

        let dispatcher = adminEstatesDispatcher(kit: kit, handle: defaultHandle, registering: [extra])
        let (port, stop) = try startServing(dispatcher)
        defer { stop() }

        let vocab = try AdminEstatesVocabulary(shape: adminEstatesShape())
        let hosted = try adminEstates(port: port)
        try #require(hosted.count == 2,
                     "default plus one registered extra must list 2 entries; got \(hosted.count)")
        for entry in hosted { expectWellFormedAdminEntry(entry, vocab) }
        #expect(hosted[0]["estateUUID"] as? String == defaultHandle.estateUUID.uuidString,
                "the default estate must be listed first even when an extra sorts before it")
        #expect(hosted[1]["estateUUID"] as? String == extra.estateUUID.uuidString)
    }
}
