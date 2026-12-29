// FederationDurableOutboxTests: applied inbound records stay out of the outbox across a reload (DUR-5).

import Testing
import Foundation
@testable import ConvergenceKitFederation
import ConvergenceKit
import ConvergenceKitFederationTestSupport
import SubstrateTypes
import PersistenceKit

extension FederationDurableOutboxTests {
    // MARK: - DUR-5: Echo still suppressed after reload

    @Test("DUR-5: applied inbound records do not enter B's outbox after B's engine reload")
    func echoStillSuppressedAfterReload() async throws {
        let storageA = try await makeStorage()
        let storageB = try await makeStorage()
        let relay = FederationRelay()

        let engineA = FederationSyncEngine(relay: relay)
        var engineB: FederationSyncEngine = FederationSyncEngine(relay: relay)
        try await engineA.enable(manifest: makeManifest(), storage: storageA)
        try await engineB.enable(manifest: makeManifest(), storage: storageB)
        try await engineA.pair(with: engineB,
                               family: HyperplaneFamilySpec(seed: 0xEC50_1234))

        // A writes a row and pushes to B.
        let rowID = UUID()
        try await writeRow(storageA, id: rowID, note: "echo-check")
        _ = try await pushUntilNonzero(engineA)

        // B applies the inbound record. Echo suppression (I-10) must prevent
        // the apply-write from populating B's outbox.
        _ = try await engineB.pull()
        try await FederationObserverDrain.wait(storage: storageB, manifest: makeManifest(), markers: [
            FederationDrainMarker(table: "items", row: [
                "id": .uuid(UUID()), "note": .text("drain-marker"), "flags": .bitmap(0)
            ])
        ])
        let bOutboxBefore = try await outboxCount(storageB)
        #expect(bOutboxBefore == 0,
                "inbound apply must not populate B's outbox (echo suppression I-10)")

        // Reload B: disable + re-enable on the same storage.
        try await engineB.disable()
        let engineB2 = FederationSyncEngine(relay: relay)
        try await engineB2.enable(manifest: makeManifest(), storage: storageB)
        try await engineA.pair(with: engineB2,
                               family: HyperplaneFamilySpec(seed: 0xEC50_1234))
        engineB = engineB2

        // A writes another record and pushes to B (reloaded).
        try await writeRow(storageA, id: rowID, note: "echo-check-v2")
        _ = try await pushUntilNonzero(engineA)
        _ = try await engineB.pull()
        try await FederationObserverDrain.wait(storage: storageB, manifest: makeManifest(), markers: [
            FederationDrainMarker(table: "items", row: [
                "id": .uuid(UUID()), "note": .text("drain-marker"), "flags": .bitmap(0)
            ])
        ])

        // B's outbox must remain empty after reload. Echo suppression is origin-based:
        // the apply-write carries origin .syncApply, and recordOutbound's guard drops it.
        // Only local writes reach recordOutbound.
        let bOutboxAfterReload = try await outboxCount(storageB)
        #expect(bOutboxAfterReload == 0,
                "echo suppression must hold after engine reload (I-10 invariant)")

        // Confirm A's outbox is clean (pushed + confirmed).
        let aOutbox = try await outboxCount(storageA)
        #expect(aOutbox == 0, "A's outbox must be empty after confirmed pushes")

        try? await engineA.disable()
        try? await engineB.disable()
    }
}
