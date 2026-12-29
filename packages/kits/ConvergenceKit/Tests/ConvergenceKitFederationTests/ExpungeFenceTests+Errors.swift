// ExpungeFenceTests+Errors.swift: expunge fence tests of fence read and delete errors.

import Testing
import Foundation
@testable import ConvergenceKitFederation
import ConvergenceKit
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory

extension FederationExpungeFenceTests {

    // MARK: Read and delete errors

    @Test func expunge_fence_read_error_fails_push() async throws {
        let storage = try await makeStorage()
        let key = UUID()
        try await queuedEntry(key: key).appendTo(storage)
        let probe = RowOpProbeStorage(base: storage, refusing: [
            .init(table: fenceTable, op: .query),
            .init(table: fenceTable, op: .count),
        ])
        let relay = ExpungeFenceRelay()
        let peer = FederationSyncEngine(relay: relay)
        try await peer.enable(manifest: manifest(), storage: try await makeStorage())
        let sender = FederationSyncEngine(relay: relay)
        try await sender.enable(manifest: manifest(), storage: probe)
        try await sender.pair(with: peer, family: HyperplaneFamilySpec(seed: 0x5259_0006))

        do {
            _ = try await sender.push()
            Issue.record("push was expected to fail on the fence read")
        } catch let error as SyncError {
            #expect(isTransportFailure(error), "a fence read failure is a transport failure, got \(error)")
        }
        #expect(relay.sentEnvelopes.isEmpty, "nothing is handed to the transport")
        #expect(try await queuedKeys(storage) == [key], "the entry stays queued")
        try await sender.disable()
        try await peer.disable()
    }

    @Test func expunge_fence_delete_error_fails_push() async throws {
        let storage = try await makeStorage()
        let key = UUID()
        try await queuedEntry(key: key).appendTo(storage)
        #expect(try await fence(storage, keys: [key]) == 1)
        let probe = RowOpProbeStorage(base: storage, refusing: [
            .init(table: outboxTable, op: .delete),
            .init(table: outboxTable, op: .deleteSync),
        ])
        let relay = ExpungeFenceRelay()
        let peer = FederationSyncEngine(relay: relay)
        try await peer.enable(manifest: manifest(), storage: try await makeStorage())
        let sender = FederationSyncEngine(relay: relay)
        try await sender.enable(manifest: manifest(), storage: probe)
        try await sender.pair(with: peer, family: HyperplaneFamilySpec(seed: 0x5259_0007))

        do {
            _ = try await sender.push()
            Issue.record("push was expected to fail on the fenced row's delete")
        } catch let error as SyncError {
            #expect(isTransportFailure(error), "a delete failure is a transport failure, got \(error)")
        }
        #expect(relay.sentEnvelopes.isEmpty, "nothing is handed to the transport")
        #expect(try await queuedKeys(storage) == [key], "the fenced row stays queued when its delete fails")
        try await sender.disable()
        try await peer.disable()
    }

    @Test(arguments: [false, true])
    func expunge_fence_read_error_aborts_append(viaTransaction: Bool) async throws {
        let storage = try await makeStorage()
        let probe = RowOpProbeStorage(base: storage, refusing: [
            .init(table: fenceTable, op: .query),
            .init(table: fenceTable, op: .count),
        ])
        let entry = try queuedEntry(key: UUID())
        do {
            try await appendEntry(entry, to: probe, viaTransaction: viaTransaction)
            Issue.record("the append was expected to throw the fence read's refusal")
        } catch {
            #expect(RowOpProbeStorage.isProbeRefusal(error), "expected the probe's refusal, got \(error)")
        }
        #expect(try await queuedKeys(storage).isEmpty, "the append commits nothing")
    }
}
