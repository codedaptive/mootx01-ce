// FederationDurableOutboxTests: a failed send keeps its outbox entries for retry (DUR-2).

import Testing
import Foundation
@testable import ConvergenceKitFederation
import ConvergenceKit
import SubstrateTypes
import PersistenceKit

extension FederationDurableOutboxTests {
    // MARK: - DUR-2: Push-failure retains outbox entries

    @Test("DUR-2: relay.send failure retains outbox entries for retry")
    func pushFailureRetainsEntries() async throws {
        let storageA = try await makeStorage()
        let storageB = try await makeStorage()
        let throwingRelay = ThrowingRelay()

        // Pair A and B with a relay that always fails on send. The relay is supplied
        // at engine construction, so the failing transport goes in at init.
        let engineA = FederationSyncEngine(relay: throwingRelay)
        let engineB = FederationSyncEngine(relay: throwingRelay)
        try await engineA.enable(manifest: makeManifest(), storage: storageA)
        try await engineB.enable(manifest: makeManifest(), storage: storageB)
        try await engineA.pair(with: engineB,
                               family: HyperplaneFamilySpec(seed: 0xDEAD_BEEF))

        // Write a row — observer populates outbox.
        let rowID = UUID()
        try await writeRow(storageA, id: rowID, note: "retry-me")
        try await waitForOutbox(storageA, minCount: 1)

        let countBefore = try await outboxCount(storageA)
        #expect(countBefore >= 1, "outbox must be populated before the failing push")

        // Push with the throwing relay. push() must not throw (it catches relay errors
        // internally) but must return pushed == 0 (no successful delivery).
        let receipt = try await engineA.push()
        #expect(receipt.pushed == 0,
                "push() must report 0 pushed when relay.send throws")

        // Entries must still be in the outbox — confirm() was NOT called.
        let countAfter = try await outboxCount(storageA)
        #expect(countAfter == countBefore,
                "outbox entries must survive a push-failure (retain-on-failure contract)")

        // Repair: switch to a working relay. Re-pair with a standard relay
        // and verify the entries are now delivered.
        let workingRelay = FederationRelay()
        let engineA2 = FederationSyncEngine(relay: workingRelay)
        let engineB2 = FederationSyncEngine(relay: workingRelay)
        // Start fresh engines but reuse storageA so outbox entries carry over.
        try? await engineA.disable()
        try? await engineB.disable()
        try await engineA2.enable(manifest: makeManifest(), storage: storageA)
        try await engineB2.enable(manifest: makeManifest(), storage: storageB)
        try await engineA2.pair(with: engineB2,
                                family: HyperplaneFamilySpec(seed: 0xDEAD_BEEF))

        let recoveredPushed = try await pushUntilNonzero(engineA2)
        #expect(recoveredPushed >= 1, "entries must deliver on retry with working relay")

        _ = try await engineB2.pull()
        let note = try await rowNote(storageB, id: rowID)
        #expect(note == "retry-me",
                "the retained entry must be delivered successfully after relay repair")

        try? await engineA2.disable()
        try? await engineB2.disable()
    }
}
