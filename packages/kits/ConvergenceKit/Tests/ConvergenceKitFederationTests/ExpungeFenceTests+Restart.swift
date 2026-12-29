// ExpungeFenceTests+Restart.swift: expunge fence tests of the fence across a storage reopen, and a new key after the fence.

import Testing
import Foundation
@testable import ConvergenceKitFederation
import ConvergenceKit
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory

extension FederationExpungeFenceTests {

    // MARK: Restart and re-add

    @Test func expunge_fence_survives_storage_reopen() async throws {
        let directory = FileManager.default.temporaryDirectory
            .appendingPathComponent("expunge-fence-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let url = directory.appendingPathComponent("estate.sqlite")
        let estateID = UUID()
        let erased = UUID(), kept = UUID()

        let first = try await openSQLite(url, estateID: estateID)
        try await writeItem(first, id: erased, note: "before-erasure")
        #expect(try await fence(first, keys: [erased]) == 1)
        await first.close()

        let second = try await openSQLite(url, estateID: estateID)
        #expect(try await fencedKeys(second) == [erased], "the fence is durable across the reopen")
        let observed = ExpungeFenceAuthorizer()
        let engine = FederationSyncEngine(relay: ExpungeFenceRelay())
        try await engine.enable(manifest: manifest(authorizer: observed), storage: second)
        try await writeItem(second, id: erased, note: "scrubbed")
        try await writeItem(second, id: kept, note: "control")
        await observed.waitForCall()
        await observed.waitForCall()
        try await engine.disable()

        #expect(try await queuedKeys(second) == [kept], "the fenced key is not queued after the reopen")
        await second.close()
    }

    @Test func expunge_fence_readd_with_new_key_syncs() async throws {
        let storage = try await makeStorage()
        let peerStorage = try await makeStorage()
        let relay = ExpungeFenceRelay()
        let peer = FederationSyncEngine(relay: relay)
        try await peer.enable(manifest: manifest(), storage: peerStorage)
        let peerKey = await peer.stateActor.localIdentity.publicKey
        let erased = UUID(), fresh = UUID()
        #expect(try await fence(storage, keys: [erased]) == 1)

        let observed = ExpungeFenceAuthorizer()
        let sender = FederationSyncEngine(relay: relay)
        try await sender.enable(manifest: manifest(authorizer: observed), storage: storage)
        try await sender.pair(with: peer, family: HyperplaneFamilySpec(seed: 0x5259_0005))
        try await writeItem(storage, id: erased, note: "erased")
        try await writeItem(storage, id: fresh, note: "readded")
        await observed.waitForCall()
        await observed.waitForCall()
        try await sender.disable()

        let resumed = FederationSyncEngine(relay: relay)
        try await resumed.enable(manifest: manifest(), storage: storage)
        #expect(try await resumed.push().pushed == 1)
        #expect(sentRecords(relay, to: peerKey).map { $0.map(\.rowKey) } == [[fresh]])
        _ = try await peer.pull()
        #expect(try await rowNote(peerStorage, id: fresh) == "readded", "a new key syncs after the fence")
        #expect(try await rowNote(peerStorage, id: erased) == nil, "the fenced key does not reach the peer")
        try await resumed.disable()
        try await peer.disable()
    }
}
