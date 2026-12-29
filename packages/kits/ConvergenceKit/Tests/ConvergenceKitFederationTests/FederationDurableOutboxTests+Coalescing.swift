// FederationDurableOutboxTests: two writes to one row coalesce to the newest entry (DUR-3).

import Testing
import Foundation
@testable import ConvergenceKitFederation
import ConvergenceKit
import SubstrateTypes
import PersistenceKit

extension FederationDurableOutboxTests {
    // MARK: - DUR-3: Coalescing

    @Test("DUR-3: two writes to same (table, row_key) coalesce to newest-HLC entry")
    func coalescingNewestHLCWins() async throws {
        let storageA = try await makeStorage()
        let storageB = try await makeStorage()
        let relay = FederationRelay()

        let engineA = FederationSyncEngine(relay: relay)
        let engineB = FederationSyncEngine(relay: relay)
        try await engineA.enable(manifest: makeManifest(), storage: storageA)
        try await engineB.enable(manifest: makeManifest(), storage: storageB)
        try await engineA.pair(with: engineB,
                               family: HyperplaneFamilySpec(seed: 0xC0A1_E5CE))

        // Write v1 then immediately v2 to the same row.
        // Both observer tasks will fire; the second (higher HLC) should coalesce
        // over the first so the outbox carries exactly one entry.
        let rowID = UUID()
        try await writeRow(storageA, id: rowID, note: "v1")
        try await writeRow(storageA, id: rowID, note: "v2")

        // The deadline only bounds failure; stop when the newest payload is queued.
        let deadline = ContinuousClock.now.advanced(by: .seconds(30))
        while true {
            let entries = try await FedOutboxStore.readBatch(from: storageA, table: fedOutboxTableName)
            if entries.count == 1, let entry = entries.first {
                let record = try JSONDecoder().decode(SyncRecord.self, from: entry.payload)
                if record.values?.entries["note"]?.asTypedValue == .text("v2") { break }
            }
            if ContinuousClock.now >= deadline { break }
            try await Task.sleep(for: .milliseconds(10))
        }

        let count = try await outboxCount(storageA)
        #expect(count == 1,
                "two writes to the same (table, row_key) must coalesce to one outbox entry")

        // The single entry must represent the latest write (v2).
        // Push and verify the peer received v2, not v1.
        let pushed = try await engineA.push().pushed
        #expect(pushed >= 1)
        _ = try await engineB.pull()
        let note = try await rowNote(storageB, id: rowID)
        #expect(note == "v2",
                "after coalescing, peer must receive the newest value (v2)")

        try? await engineA.disable()
        try? await engineB.disable()
    }
}
