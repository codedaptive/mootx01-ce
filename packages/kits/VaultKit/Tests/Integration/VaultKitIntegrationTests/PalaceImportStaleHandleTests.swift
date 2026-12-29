// When the estate closes during the last triple's capture, the import fails
// with the closed handle, keeping the drawers and fact row without a receipt.

import Foundation
import Testing
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import VaultKit

@Suite("Palace import with a stale estate handle")
struct PalaceImportStaleHandleTests {
    @Test("a palace import whose estate closes during the last triple's capture fails with the closed handle")
    func palaceImportWhoseEstateClosesDuringLastTripleCaptureFailsWithClosedHandle() async throws {
        let now = Date(timeIntervalSince1970: 1_790_000_000)
        let kit = GeniusLocusKit()
        let closer = EstateHandleCloser(kit: kit)
        let rawStorage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let storage = ImportTailHookStorage(base: rawStorage, afterInsert: { table, values in
            // Close during the last triple's capture, after the confidence fact's
            // insert has completed. The closed handle fails the import, leaving
            // the drawers and fact row in the estate.
            if table == "kg_facts", values["subject"] == .text("t_minimal_0002"),
               values["predicate"] == .text("temporal:confidence") {
                try await closer.close()
            }
        })
        let owner = OwnerCredentials(ownerIdentifier: "palace-stale-handle")
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        let handle = try await kit.open(storage: storage, owner: owner, now: now)
        await closer.setHandle(handle)

        do {
            _ = try await PalaceBridge(kit: kit).importPalace(
                at: PalaceImportTestSupport.fixturePalaceURL, into: handle, now: now)
            Issue.record("expected GeniusLocusKitError.estateNotOpen")
        } catch {
            if (error as? GeniusLocusKitError) != .estateNotOpen(estateUUID: handle.estateUUID) {
                Issue.record("expected GeniusLocusKitError.estateNotOpen for the handle, got \(error)")
            }
        }

        let reopened = try await kit.open(storage: storage, owner: owner, now: now)
        defer { Task { try? await kit.close(reopened) } }
        #expect(try await kit.recall(
            reopened, RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .structured, limit: 1),
            now: now
        ).count > 0)
        #expect(try await kit.readDiaryEntries(
            in: reopened, agentName: VaultBridge.receiptAgentName, now: now
        ).filter { $0.entry.contains("\"operation\":\"palace-bridge-import\"") }.isEmpty)
        let facts = try await kit.kgFacts(in: reopened, subjectEq: "t_minimal_0002")
        let fact = try #require(facts.first { $0.predicate == "temporal:confidence" })
        #expect(!fact.isFactVectorsIndexed)
    }
}

