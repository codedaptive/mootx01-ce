// FederationPairingTests: paired engines replicate, and the pairing survives disable and re-enable.

import Testing
import Foundation
import SubstrateTypes
import ConvergenceKit
@testable import ConvergenceKitFederation
import PersistenceKit

extension FederationPairingTests {
    @Test("records written on A replicate to B after push/pull")
    func inProcessPairingPushPull() async throws {
        let storageA = try await makeStorage()
        let storageB = try await makeStorage()
        let relay = FederationRelay()
        let engineA = FederationSyncEngine(relay: relay)
        let engineB = FederationSyncEngine(relay: relay)

        try await engineA.enable(manifest: makeManifest(), storage: storageA)
        try await engineB.enable(manifest: makeManifest(), storage: storageB)

        let family = HyperplaneFamilySpec(seed: 0xDEADBEEF)
        try await engineA.pair(with: engineB, family: family)

        // Write on A.
        let rowID = UUID()
        _ = try await storageA.rowStore.insert(
            table: "items",
            values: [
                "id": .uuid(rowID),
                "note": .text("hello from A"),
                "flags": .bitmap(0x01)
            ]
        )

        // A pushes once its observer queues the row; B pulls.
        let pushed = try await pushUntilNonzero(engineA)
        #expect(pushed > 0, "A should have pushed at least one record")

        let pullReceipt = try await engineB.pull()
        #expect(pullReceipt.pulled > 0, "B should have pulled at least one record")

        // Verify the row exists on B.
        let rows = try await storageB.rowStore.query(
            table: "items",
            where: .eq(Column(table: "items", name: "id"), .uuid(rowID))
        )
        #expect(rows.count == 1, "row should have replicated to B")
        #expect(rows[0]["note"] == .text("hello from A"))
        #expect(rows[0]["flags"] == .bitmap(0x01))

        try await engineA.disable()
        try await engineB.disable()
    }

    // MARK: - Pairing persistence

    /// The paired peer list survives a disable and re-enable cycle. Both sides persist to
    /// `_fed_peers`. On re-enable against the same storage, `reloadPeers()` rebuilds the
    /// in-memory list without an explicit `pair()` call. Push and pull then work as before.
    @Test("paired peers persisted to _fed_peers survive disable and re-enable")
    func pairingPersistenceAcrossReopen() async throws {
        let storageA = try await makeStorage()
        let storageB = try await makeStorage()

        // First session: pair and do one successful push/pull.
        let relay = FederationRelay()
        let engineA1 = FederationSyncEngine(relay: relay)
        let engineB1 = FederationSyncEngine(relay: relay)
        let manifest = makeManifest()
        try await engineA1.enable(manifest: manifest, storage: storageA)
        try await engineB1.enable(manifest: manifest, storage: storageB)
        try await engineA1.pair(with: engineB1, family: HyperplaneFamilySpec(seed: 0x1234_ABCD))

        let firstRowID = UUID()
        _ = try await storageA.rowStore.insert(
            table: "items",
            values: ["id": .uuid(firstRowID), "note": .text("pre-disable"), "flags": .bitmap(0)]
        )
        let pushed1 = try await pushUntilNonzero(engineA1)
        #expect(pushed1 > 0, "first push must succeed")
        let pulled1 = try await engineB1.pull()
        #expect(pulled1.pulled > 0, "first pull must succeed")

        // Disable both engines — peers are cleared from in-memory list.
        try await engineA1.disable()
        try await engineB1.disable()

        // Second session: new engine instances, SAME storage, SAME relay.
        // Do NOT call pair() — peers must reload from _fed_peers automatically.
        let engineA2 = FederationSyncEngine(relay: relay)
        let engineB2 = FederationSyncEngine(relay: relay)
        try await engineA2.enable(manifest: manifest, storage: storageA)
        try await engineB2.enable(manifest: manifest, storage: storageB)

        let secondRowID = UUID()
        _ = try await storageA.rowStore.insert(
            table: "items",
            values: ["id": .uuid(secondRowID), "note": .text("post-reopen"), "flags": .bitmap(0)]
        )
        let pushed2 = try await pushUntilNonzero(engineA2)
        #expect(pushed2 > 0, "push after re-enable must succeed — peer list reloaded from _fed_peers")
        let pulled2 = try await engineB2.pull()
        #expect(pulled2.pulled > 0, "pull after re-enable must succeed — peer list reloaded from _fed_peers")

        // Verify the post-reopen row arrived on B.
        let rows = try await storageB.rowStore.query(
            table: "items",
            where: .eq(Column(table: "items", name: "id"), .uuid(secondRowID))
        )
        #expect(rows.count == 1, "post-reopen row must replicate to B without explicit re-pairing")

        try await engineA2.disable()
        try await engineB2.disable()
    }
}
