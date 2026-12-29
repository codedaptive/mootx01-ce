// ExpungeFenceTests+LocalWrites.swift: expunge fence tests of local writes to a fenced key.

import Testing
import Foundation
@testable import ConvergenceKitFederation
import ConvergenceKit
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory

extension FederationExpungeFenceTests {

    // MARK: Local writes to a fenced key

    @Test func expunge_fence_scrub_update_is_not_queued() async throws {
        let storage = try await makeStorage()
        let erased = UUID(), kept = UUID()
        try await writeItem(storage, id: erased, note: "before-erasure")
        #expect(try await fence(storage, keys: [erased]) == 1)

        let observed = ExpungeFenceAuthorizer()
        let engine = FederationSyncEngine(relay: ExpungeFenceRelay())
        try await engine.enable(manifest: manifest(authorizer: observed), storage: storage)
        try await writeItem(storage, id: kept, note: "control")       // an unfenced insert queues
        try await writeItem(storage, id: erased, note: "scrubbed")    // the fenced key's local update must not
        await observed.waitForCall()
        await observed.waitForCall()
        try await engine.disable()

        #expect(try await queuedKeys(storage) == [kept])
        #expect(try await rowNote(storage, id: erased) == "scrubbed", "the local scrub still writes the row")
    }

    @Test func expunge_fence_field_lww_does_not_requeue_or_restamp() async throws {
        let storage = try await makeStorage()
        let erased = UUID(), kept = UUID()
        try await writeItem(storage, id: erased, note: "before-erasure")
        #expect(try await fence(storage, keys: [erased]) == 1)

        let observed = ExpungeFenceAuthorizer()
        let engine = FederationSyncEngine(relay: ExpungeFenceRelay())
        try await engine.enable(
            manifest: manifest(policy: .fieldLevelLWW, authorizer: observed), storage: storage)
        try await writeItem(storage, id: kept, note: "control")
        try await writeItem(storage, id: erased, note: "scrubbed")
        await observed.waitForCall()
        await observed.waitForCall()
        try await engine.disable()

        #expect(try await queuedKeys(storage) == [kept])
        #expect(try await sideRows(storage, table: FederationStateActor.fedSyncMetaColsTable, key: kept) > 0,
                "the control write stamps its column HLCs")
        #expect(try await sideRows(storage, table: FederationStateActor.fedSyncMetaColsTable, key: erased) == 0,
                "the fenced key's column HLCs are not restamped")
        #expect(try await sideRows(storage, table: FederationStateActor.fedSyncMetaTable, key: erased) == 0,
                "the fenced key's row HLC is not restamped")
    }
}
