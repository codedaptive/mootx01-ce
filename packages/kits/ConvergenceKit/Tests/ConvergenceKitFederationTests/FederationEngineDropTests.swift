// FederationEngineDropTests.swift
//
// A released engine ends its observer subscriptions. `FederationStateActor.enable`
// starts one observer Task per push-eligible table, and each Task iterates a storage
// observer stream. `disable()` cancels and awaits those Tasks. When the engine is
// released without `disable()`, the actor's deinit cancels them. Either way the
// streams terminate.
//
//   1. releasedEnabledEngineTerminatesObserverStreams: enable, then release the engine
//      with no disable(). Every observer stream it opened must terminate, because
//      FederationStateActor's deinit cancels each observer Task.
//   2. disableThenReleaseTerminatesObserverStreams: enable, disable, release. Every
//      observer stream must terminate: disable() cancels and awaits each observer Task,
//      so the release finds none left to cancel.
//
// The seam is a test-local Storage wrapper. Its observer relays each base stream into
// a stream of its own and counts the streams it opened and the ones that terminated.
// AsyncStream runs `onTermination` when a consumer cancels or drops the stream, so the
// terminated count moves only when a subscription really ends.

import Testing
import Foundation
@testable import ConvergenceKitFederation
import ConvergenceKit
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory

@Suite("Federation: a released engine ends its observer streams")
struct FederationEngineDropTests {

    private func makeBaseStorage() async throws -> any Storage {
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory
        ))
        try await storage.open(schema: SchemaDeclaration(
            kitID: "TestKit",
            version: 1,
            tables: [
                TableDeclaration(
                    name: "items",
                    columns: [.uuid("id"), .text("note"), .bitmap("flags")],
                    primaryKey: ["id"]
                )
            ]
        ))
        return storage
    }

    private func makeManifest() -> SyncManifest {
        SyncManifest(
            kitID: "TestKit",
            schemaVersion: 1,
            zoneIdentifier: "zone-test",
            tables: [SyncedTable(name: "items", primaryKeyColumn: "id",
                                 conflictPolicy: .lastWriterWinsByHLC)]
        )
    }

    @Test("a released enabled engine terminates every observer stream it opened, with no disable")
    func releasedEnabledEngineTerminatesObserverStreams() async throws {
        // Pins: releasing an enabled engine without disable() ends the observer
        // streams it opened. FederationStateActor's deinit cancels each observer
        // Task, and the cancelled Task stops iterating, which terminates its stream.
        let tally = StreamTally()
        let base = try await makeBaseStorage()
        let storage = ObserverTallyStorage(base: base, tally: tally)
        var engine: FederationSyncEngine? = FederationSyncEngine(relay: FederationRelay())
        try await engine?.enable(manifest: makeManifest(), storage: storage)
        try #require(tally.observed == 1, "one push-eligible table opens one observer stream")

        engine = nil
        try await waitForTermination(tally)
        #expect(tally.terminated == tally.observed,
                "every observer stream the released engine opened must terminate")
    }

    @Test("a disabled engine terminates every observer stream it opened, once released")
    func disableThenReleaseTerminatesObserverStreams() async throws {
        // Pins: disable() followed by release leaves no observer subscription.
        // disable() cancels and awaits each observer Task, which ends its stream,
        // and the deinit that follows has no Task left to cancel.
        let tally = StreamTally()
        let base = try await makeBaseStorage()
        let storage = ObserverTallyStorage(base: base, tally: tally)
        var engine: FederationSyncEngine? = FederationSyncEngine(relay: FederationRelay())
        try await engine?.enable(manifest: makeManifest(), storage: storage)
        try #require(tally.observed == 1, "one push-eligible table opens one observer stream")

        try await engine?.disable()
        engine = nil
        try await waitForTermination(tally)
        #expect(tally.terminated == tally.observed,
                "disable() must end every observer stream before the engine is released")
    }
}
