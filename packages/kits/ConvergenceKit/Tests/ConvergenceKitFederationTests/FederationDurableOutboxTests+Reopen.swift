// FederationDurableOutboxTests: outbox entries survive disable and re-enable (DUR-1, DUR-4).

import Testing
import Foundation
@testable import ConvergenceKitFederation
import ConvergenceKit
import SubstrateTypes
import PersistenceKit

extension FederationDurableOutboxTests {
    // MARK: - DUR-1: Durability across engine reopen

    @Test("DUR-1: outbox entries survive disable/enable cycle and deliver on next push")
    func outboxSurvivesReopen() async throws {
        let storageA = try await makeStorage()
        let storageB = try await makeStorage()
        let relay = FederationRelay()

        // Initial enable and pair. Both engines take the relay at construction.
        let engineA = FederationSyncEngine(relay: relay)
        let engineB = FederationSyncEngine(relay: relay)
        try await engineA.enable(manifest: makeManifest(), storage: storageA)
        try await engineB.enable(manifest: makeManifest(), storage: storageB)
        try await engineA.pair(with: engineB,
                               family: HyperplaneFamilySpec(seed: 0xABCD_1234))

        // Write a row on A — observer will populate outbox.
        let rowID = UUID()
        try await writeRow(storageA, id: rowID, note: "before-reopen")
        try await waitForOutbox(storageA, minCount: 1)
        let countBeforeReopen = try await outboxCount(storageA)
        #expect(countBeforeReopen >= 1, "outbox must have at least one entry after write")

        // Disable A (entries remain — durability contract). Do NOT push.
        try await engineA.disable()
        let countAfterDisable = try await outboxCount(storageA)
        #expect(countAfterDisable == countBeforeReopen,
                "disable() must NOT clear the durable outbox (entries survive for next push)")

        // Re-enable A and re-pair with B on the same storage.
        let engineA2 = FederationSyncEngine(relay: relay)
        try await engineA2.enable(manifest: makeManifest(), storage: storageA)
        try await engineA2.pair(with: engineB,
                                family: HyperplaneFamilySpec(seed: 0xABCD_1234))

        // Push on reloaded engine: should deliver the surviving entry.
        let pushed = try await pushUntilNonzero(engineA2)
        #expect(pushed >= 1, "reloaded engine must deliver surviving outbox entry")

        // Verify B received the record.
        _ = try await engineB.pull()
        let note = try await rowNote(storageB, id: rowID)
        #expect(note == "before-reopen",
                "peer B must receive the record that survived the engine reopen")

        // Outbox must be empty after successful push (entries confirmed).
        let countAfterPush = try await outboxCount(storageA)
        #expect(countAfterPush == 0, "outbox must be empty after confirmed push")

        try? await engineA2.disable()
        try? await engineB.disable()
    }

    // MARK: - DUR-4: Drain-on-enable

    @Test("DUR-4: leftover outbox entries survive disable and are found by re-enable")
    func drainOnEnableFindsLeftovers() async throws {
        let storageA = try await makeStorage()
        let storageB = try await makeStorage()
        let relay = FederationRelay()

        let engineA = FederationSyncEngine(relay: relay)
        let engineB = FederationSyncEngine(relay: relay)
        try await engineA.enable(manifest: makeManifest(), storage: storageA)
        try await engineB.enable(manifest: makeManifest(), storage: storageB)
        try await engineA.pair(with: engineB,
                               family: HyperplaneFamilySpec(seed: 0xFEED_CAFE))

        // Write WITHOUT pushing so entries accumulate in the outbox.
        let rowID = UUID()
        try await writeRow(storageA, id: rowID, note: "leftover")
        try await waitForOutbox(storageA, minCount: 1)

        // Disable A — entries must remain (durable leave-in-place).
        try await engineA.disable()
        let countAfterDisable = try await outboxCount(storageA)
        #expect(countAfterDisable >= 1,
                "outbox entries must persist through disable() — drain-on-enable requires them")

        // Re-enable: FederationStateActor.enable() calls FedOutboxStore.count()
        // and logs leftover entries. Verify entries are still present (visible
        // to the drain-on-enable logic).
        let engineA2 = FederationSyncEngine(relay: relay)
        try await engineA2.enable(manifest: makeManifest(), storage: storageA)
        let countAfterEnable = try await outboxCount(storageA)
        #expect(countAfterEnable == countAfterDisable,
                "enable() must NOT consume outbox entries — host triggers push() separately")

        // Re-pair and push to drain the leftovers.
        try await engineA2.pair(with: engineB,
                                family: HyperplaneFamilySpec(seed: 0xFEED_CAFE))
        let pushed = try await pushUntilNonzero(engineA2)
        #expect(pushed >= 1, "push() must drain the leftover entries after re-enable")
        _ = try await engineB.pull()
        #expect(try await rowNote(storageB, id: rowID) == "leftover",
                "leftover entry must be delivered after drain-on-enable push cycle")

        try? await engineA2.disable()
        try? await engineB.disable()
    }
}
