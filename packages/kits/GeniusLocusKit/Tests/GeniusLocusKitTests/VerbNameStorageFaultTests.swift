import Foundation
import Testing
import CorpusKit
import CorpusKitWholeRecordDense
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitTestSupport
@testable import GeniusLocusKit

@Suite("Storage fault names the Swift verb")
struct VerbNameStorageFaultTests {
    @Test(arguments: [
        ("captureTunnel", "drawers"),
        ("acceptKGFact", "kg_facts"),
        ("declineKGFact", "kg_facts"),
        ("markRecallUsed", "recall_trace"),
        ("countRecallTraces", "recall_trace"),
        ("reanchorAnchor", "drawers"),
        ("similarRecall", "drawers"),
        ("matrixRefreshStatus", "matrix_state"),
        ("resolveEnrichmentProposal", "drawers"),
        ("captureKGFact", "drawers"),
        ("captureKGFactStore", "manifest"),
        ("captureKGFactCounter", "manifest"),
        ("rebuildDerivedAccelerators", "drawers"),
    ])
    func storageFaultNamesTheSwiftVerb(_ expected: String, table: String) async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "verb-name-fault")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let cell = FaultCell(table: table)
        let faulting = FaultingStorage(wrapping: storage, cell: cell)
        let handle = try await kit.open(storage: faulting, owner: owner, now: fixedReferenceTime)
        var rowID = "target"
        if ["captureTunnel", "acceptKGFact", "declineKGFact", "reanchorAnchor",
            "similarRecall", "resolveEnrichmentProposal", "captureKGFact"].contains(expected) {
            let frame = CaptureFrame(content: "fault source", channel: .typed, room: "r1",
                                     latticeAnchor: .udc("000"), addedBy: "reviewer",
                                     embeddingModelID: "test-model-v1")
            rowID = try await kit.capture(handle, frame, now: fixedReferenceTime).id
        }
        if expected == "acceptKGFact" || expected == "declineKGFact" {
            rowID = try await kit.captureKGFact(handle, subject: "subject", predicate: "predicate",
                                                object: "object", sourceDrawerID: rowID,
                                                now: fixedReferenceTime).id
        }
        if expected == "captureKGFactCounter" {
            _ = try await kit.captureKGFact(handle, subject: "first", predicate: "predicate",
                                            object: "object", now: fixedReferenceTime)
        }
        if expected == "matrixRefreshStatus" {
            try await storage.migrate(to: MatrixRecordStore.schemaDeclaration)
        }
        if expected == "similarRecall" {
            let corpus = try await attachedCorpus(
                kit, handle, models: [.lsa(provider: FirstWordAxisProvider(modelID: "verb-fault"))])
            try await corpus.indexContent(id: rowID, now: fixedReferenceTime)
            try await kit.registerCorpus(corpus, for: handle)
            guard case let .hits(pairs) = await corpus.floatNearest(query: "fault source", limit: 1) else {
                Issue.record("Expected a dense hit before arming the drawer fault")
                return
            }
            try #require(pairs.contains { $0.itemID == rowID })
        }
        cell.arm(.transactionConflict(detail: "verb fault"))
        let error = await #expect(throws: VerbError.self) {
            switch expected {
            case "captureTunnel":
                let frame = TunnelCaptureFrame(sourceWing: "source", sourceRoom: "r1",
                    targetWing: "target", targetRoom: "r2", label: "related", addedBy: "reviewer",
                    sourceDrawerId: rowID)
                _ = try await kit.captureTunnel(handle, frame, now: fixedReferenceTime)
            case "acceptKGFact":
                try await kit.acceptKGFact(handle, rowID: rowID, changedBy: "reviewer", now: fixedReferenceTime)
            case "declineKGFact":
                try await kit.declineKGFact(handle, rowID: rowID, changedBy: "reviewer", now: fixedReferenceTime)
            case "markRecallUsed":
                _ = try await kit.markRecallUsed(handle, target: rowID, now: fixedReferenceTime)
            case "countRecallTraces":
                _ = try await kit.countRecallTraces(handle)
            case "reanchorAnchor":
                try await kit.reanchorAnchor(handle, rowID: rowID, toLattice: .udc("1"),
                                             changedBy: "reviewer", reason: "repair", now: fixedReferenceTime)
            case "similarRecall":
                _ = try await kit.similarRecall(handle, query: "fault source", limit: 1, filter: .unconfirmed)
            case "matrixRefreshStatus":
                _ = try await kit.matrixRefreshStatus(handle)
            case "resolveEnrichmentProposal":
                try await kit.resolveEnrichmentProposal(in: handle, rowID: rowID, wikidataQID: "Q42",
                                                        changedBy: "reviewer", now: fixedReferenceTime)
            case "captureKGFact":
                _ = try await kit.captureKGFact(handle, subject: "subject", predicate: "predicate",
                                                object: "object", sourceDrawerID: rowID, now: fixedReferenceTime)
            case "captureKGFactStore", "captureKGFactCounter":
                _ = try await kit.captureKGFact(handle, subject: "subject", predicate: "predicate",
                                                object: "object", now: fixedReferenceTime)
            case "rebuildDerivedAccelerators":
                try await kit.rebuildDerivedAccelerators(for: handle, now: fixedReferenceTime)
            default:
                Issue.record("Unexpected test row: \(expected)")
            }
        }
        guard case let .underlyingStorageFailure(verb, errorClass, reason)? = error else {
            Issue.record("Expected storage failure, got \(String(describing: error))")
            return
        }
        #expect(verb == (["captureKGFactStore", "captureKGFactCounter"].contains(expected) ? "captureKGFact" : expected))
        #expect(errorClass == .transactionConflict)
        if ["rebuildDerivedAccelerators", "captureKGFactStore", "captureKGFactCounter"].contains(expected) {
            #expect(reason == "transaction conflict: verb fault")
        }
    }

    @Test
    func foldFailureNamesTheFoldVerb() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "fold-verb-fault")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let handle = try await kit.open(storage: storage, owner: owner, now: fixedReferenceTime)
        let frame = CaptureFrame(content: "fold source", channel: .typed, room: "r1",
                                 latticeAnchor: .udc("000"), addedBy: "reviewer",
                                 embeddingModelID: "test-model-v1")
        let rowID = try await kit.capture(handle, frame, now: fixedReferenceTime).id
        let indexStorage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let cell = FaultCell(table: "corpus_provider_counts")
        let faulting = FaultingStorage(wrapping: indexStorage, cell: cell)
        let corpus = try await attachedCorpus(kit, handle, models: [.deterministic], storage: faulting)
        try await kit.registerCorpus(corpus, for: handle)
        cell.arm(.transactionConflict(detail: "fold fault"))
        let error = await #expect(throws: VerbError.self) {
            try await kit.withdraw(handle, WithdrawFrame(rowID: rowID), now: fixedReferenceTime)
        }
        guard case let .underlyingEstateFailure(verb, _)? = error else {
            Issue.record("Expected underlyingEstateFailure, got \(String(describing: error))")
            return
        }
        #expect(verb == "foldDerivedSourceMutation")
    }

    @Test
    func matrixRefreshStatusMapsCorruptWatermark() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "matrix-status-corrupt")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let handle = try await kit.open(storage: storage, owner: owner, now: fixedReferenceTime)
        try await storage.migrate(to: MatrixRecordStore.schemaDeclaration)
        let estateID = handle.estateUUID.uuidString.lowercased()
        try await storage.rowStore.upsert(table: "matrix_state", values: [
            "estate_id": .text(estateID), "active_generation": .text("corrupt"),
            "migration_phase": .text("complete"), "reclaimed_bytes": .int(0)
        ], conflictColumns: ["estate_id"])
        try await storage.rowStore.upsert(table: "matrix_generations", values: [
            "estate_id": .text(estateID), "generation": .text("corrupt"), "phase": .text("ready"),
            "cell_count": .int(0), "live_row_count": .int(0), "last_physical_ms": .int(0),
            "last_logical": .int(Int64.max), "last_node": .int(0), "decayed_as_of_ms": .int(0),
            "updated_at": .timestamp(fixedReferenceTime)
        ], conflictColumns: ["estate_id", "generation"])
        let error = await #expect(throws: VerbError.self) {
            _ = try await kit.matrixRefreshStatus(handle)
        }
        guard case let .underlyingEstateFailure(verb, _)? = error else {
            Issue.record("Expected underlyingEstateFailure, got \(String(describing: error))")
            return
        }
        #expect(verb == "matrixRefreshStatus")
    }
}
