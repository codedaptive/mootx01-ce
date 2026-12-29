// Closing the estate after the last fact insert fails the import with estateNotOpen
// (captureKGFact's check after the insert, then endDeferredFactVectors' refusal of
// the handle); the import writes no receipt.
// When the facts loop also fails, end's refusal is the error the import throws.

import Foundation
import Testing
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import VaultKit

@Suite("JSON seed import with a closed estate")
struct JsonImportSeedClosedEstateTests {
    @Test("closing after the last fact fails the import without a receipt")
    func importSeedAfterLastFactClosesEstate() async throws {
        let seedURL = FileManager.default.temporaryDirectory
            .appendingPathComponent("json-closed-estate-\(UUID().uuidString).json")
        defer { try? FileManager.default.removeItem(at: seedURL) }
        let seed = """
        {"format_version":1,"name":"closed-estate",
         "records":[{"id":"r1","content":"A planning meeting is scheduled.",
                     "event_time":"2026-01-03T09:00:00Z","room":"planning"}],
         "facts":[{"subject":"meeting","predicate":"kind","object":"planning","record_id":"r1"},
                  {"subject":"meeting","predicate":"scheduled_on","object":"Thursday","record_id":"r1"}]}
        """
        try Data(seed.utf8).write(to: seedURL)

        let kit = GeniusLocusKit()
        let closer = EstateHandleCloser(kit: kit)
        let rawStorage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let storage = ImportTailHookStorage(base: rawStorage, afterInsert: { table, values in
            if table == "kg_facts", values["subject"] == .text("meeting"),
               values["predicate"] == .text("scheduled_on") {
                try await closer.close()
            }
        })
        let owner = OwnerCredentials(ownerIdentifier: "json-seed-closed-estate")
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Date(timeIntervalSince1970: 1_767_225_600))
        let handle = try await kit.open(storage: storage, owner: owner, now: Date(timeIntervalSince1970: 1_767_225_600))
        await closer.setHandle(handle)

        do {
            _ = try await JsonImportBridge(kit: kit).importSeed(
                at: seedURL, into: handle, now: Date(timeIntervalSince1970: 1_790_000_000))
            Issue.record("expected the closed estate to fail the seed import")
        } catch {
            #expect((error as? GeniusLocusKitError) == .estateNotOpen(estateUUID: handle.estateUUID))
        }

        let reopened = try await kit.open(storage: storage, owner: owner, now: Date(timeIntervalSince1970: 1_767_225_600))
        defer { Task { try? await kit.close(reopened) } }
        #expect(try await kit.recall(
            reopened, RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .structured, limit: 1),
            now: Date(timeIntervalSince1970: 1_790_000_000)
        ).count > 0)
        #expect(try await kit.readDiaryEntries(
            in: reopened, agentName: VaultBridge.receiptAgentName, now: Date(timeIntervalSince1970: 1_767_225_600)
        ).filter { $0.entry.contains("\"operation\":\"json-import\"") }.isEmpty)
    }

    @Test("end's refusal wins over the facts loop's error")
    func endRefusalWinsOverFactsLoopError() async throws {
        let seedURL = FileManager.default.temporaryDirectory
            .appendingPathComponent("json-closed-estate-error-\(UUID().uuidString).json")
        defer { try? FileManager.default.removeItem(at: seedURL) }
        let seed = """
        {"format_version":1,"name":"closed-estate",
         "records":[{"id":"r1","content":"A planning meeting is scheduled.",
                     "event_time":"2026-01-03T09:00:00Z","room":"planning"}],
         "facts":[{"subject":"meeting","predicate":"kind","object":"planning","record_id":"r1"},
                  {"subject":"meeting","predicate":"scheduled_on","object":"Thursday","record_id":"r1"}]}
        """
        try Data(seed.utf8).write(to: seedURL)

        let kit = GeniusLocusKit()
        let closer = EstateHandleCloser(kit: kit)
        let rawStorage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let storage = ImportTailHookStorage(base: rawStorage, afterInsert: { table, values in
            if table == "kg_facts", values["subject"] == .text("meeting"),
               values["predicate"] == .text("scheduled_on") {
                try await closer.close()
                throw InjectedFactPassFailure()
            }
        })
        let owner = OwnerCredentials(ownerIdentifier: "json-seed-closed-estate-error")
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Date(timeIntervalSince1970: 1_767_225_600))
        let handle = try await kit.open(storage: storage, owner: owner, now: Date(timeIntervalSince1970: 1_767_225_600))
        await closer.setHandle(handle)

        do {
            _ = try await JsonImportBridge(kit: kit).importSeed(
                at: seedURL, into: handle, now: Date(timeIntervalSince1970: 1_790_000_000))
            Issue.record("expected the closed estate to fail the seed import")
        } catch {
            #expect((error as? GeniusLocusKitError) == .estateNotOpen(estateUUID: handle.estateUUID))
        }
    }
}
