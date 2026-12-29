// EnrichmentRetryReadsTests.swift
//
// The Q-ID retry supply (`GeniusLocusKit.qidPendingDrawers(in:limit:)`)
// reads the whole estate, so a qid-pending drawer that sorts after the
// 512th row is still retried, and an undecodable row neither stops the read
// nor joins the batch. Twins of the Rust
// `mr8b_qid_retry_reaches_pending_drawer_past_scan_cap` and
// `mr8c_qid_retry_skips_corrupt_row_inside_scan_cap` in
// NeuronKit/rust/src/estate_maintenance_reader.rs.

import Foundation
import GeniusLocusKitTestSupport
import PersistenceKit
import PersistenceKitInMemory
import Testing

@testable import GeniusLocusKit
@testable import LocusKit

@Suite("EnrichmentRetryReads — Q-ID retry supply")
struct EnrichmentRetryReadsTests {

    @Test("retry status writes its audit and accepts quiesced estates", arguments: [false, true])
    func updateEnrichmentStatusWritesAuditedRetry(quiesced: Bool) async throws {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let handle = try await kit.provision(
            newDatabase: try await newEstateDatabase(storage), storage: storage,
            owner: OwnerCredentials(ownerIdentifier: "retry"),
            params: EstateProvisionParams(estateName: "Retry", kind: .glk, zoomWindowLow: 1,
                zoomWindowHigh: 10, frameworkProfile: "KnowledgeWork", syncMode: .none),
            embeddingModels: [.deterministic], now: fixedReferenceTime)
        let estate = try await kit.estate(for: handle)
        let now = Date(timeIntervalSince1970: 1_800_000_000)
        let id = "00000000-0000-4000-8000-000000000001"
        try await estate.store.addDrawer(Drawer(
            id: id, content: "retry", parentNodeId: "70000000-0000-4000-8000-000000000000",
            addedBy: "retry", filedAt: now, eventTime: now, embeddingModelID: "model", udcCode: "001"), now: now)
        if quiesced { try await kit.quiesce(handle) }
        try await kit.updateEnrichmentStatus(in: handle, rowID: id, newProvenance: 137_438_953_474,
                                             changedBy: "maintenance-daemon", now: now)
        let drawer = try #require(try await estate.allDrawers().first { $0.id == id })
        #expect(drawer.provenance == 137_438_953_474)
        let audit = try await kit.auditTrail(in: handle, rowID: id)
        #expect(audit.contains { $0.actor == "maintenance-daemon" && $0.reason == "maintenance: enrichment-status retry" })
        try await kit.close(handle)
        let error = await #expect(throws: GeniusLocusKitError.self) {
            try await kit.updateEnrichmentStatus(in: handle, rowID: id, newProvenance: 2, changedBy: "maintenance-daemon", now: now)
        }
        if case .estateNotOpen = error {} else { Issue.record("expected estateNotOpen, got \(String(describing: error))") }
    }

    @Test("a qid-pending drawer past the 512th row is in the retry batch")
    func qidPendingDrawerPastFiveTwelveIsReached() async throws {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let handle = try await kit.provision(
            newDatabase: try await newEstateDatabase(storage),
            storage: storage,
            owner: OwnerCredentials(ownerIdentifier: "owner-retry-reads"),
            params: EstateProvisionParams(
                estateName: "Retry Reads Estate", kind: .glk,
                zoomWindowLow: 1, zoomWindowHigh: 10,
                frameworkProfile: "KnowledgeWork", syncMode: .none),
            embeddingModels: [.deterministic], now: fixedReferenceTime)
        let estate = try await kit.estate(for: handle)
        let now = Date(timeIntervalSince1970: 1_800_000_000)
        // The retry read does not resolve nodes, so one fixed parent serves.
        let parent = "70000000-0000-4000-8000-000000000000"

        // 522 drawers, each filed one second after the last, with zero-padded
        // content, so (eventTime, content, id) order is filing order.
        let count = 512 + 10
        var lastID = ""
        for i in 0..<count {
            let id = String(format: "00000000-0000-4000-8000-%012d", i + 1)
            let filedAt = Date(timeIntervalSince1970: 1_700_000_000 + Double(i))
            try await estate.store.addDrawer(Drawer(
                id: id, content: String(format: "content-%04d", i), parentNodeId: parent,
                addedBy: "retry-reads", filedAt: filedAt, eventTime: filedAt,
                embeddingModelID: "minilm-v6", udcCode: "001"), now: now)
            lastID = id
        }

        // Enrichment status lives in provenance bits 36-41; 1 is qid_pending.
        let last = try #require(try await kit.allDrawers(in: handle).first { $0.id == lastID })
        let statusMask: Int64 = 0x3F << 36
        let pending = (last.provenance & ~statusMask)
            | (Int64(EnrichmentStatus.qidPending.rawValue) << 36)
        try await kit.updateEnrichmentStatus(
            in: handle, rowID: lastID, newProvenance: pending, changedBy: "test", now: now)

        let batch = try await kit.qidPendingDrawers(in: handle).map(\.id)
        #expect(batch == [lastID])
    }

    /// A qid-pending drawer at row 6 whose lineageID is then overwritten with
    /// text that is not a UUID cannot be decoded. The full read skips it, so
    /// the batch is the pending drawer filed after the 512th row alone: the
    /// corrupt row neither aborts the read nor is retried as pending. Twin of
    /// the Rust `mr8c_qid_retry_skips_corrupt_row_inside_scan_cap`.
    @Test("a corrupt row in the first 512 neither stops nor joins the retry batch")
    func corruptRowInFirstFiveTwelveIsSkipped() async throws {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let handle = try await kit.provision(
            newDatabase: try await newEstateDatabase(storage),
            storage: storage,
            owner: OwnerCredentials(ownerIdentifier: "owner-retry-reads"),
            params: EstateProvisionParams(
                estateName: "Retry Reads Estate", kind: .glk,
                zoomWindowLow: 1, zoomWindowHigh: 10,
                frameworkProfile: "KnowledgeWork", syncMode: .none),
            embeddingModels: [.deterministic], now: fixedReferenceTime)
        let estate = try await kit.estate(for: handle)
        let now = Date(timeIntervalSince1970: 1_800_000_000)
        let parent = "70000000-0000-4000-8000-000000000000"

        let count = 512 + 10
        var ids: [String] = []
        for i in 0..<count {
            let id = String(format: "00000000-0000-4000-8000-%012d", i + 1)
            let filedAt = Date(timeIntervalSince1970: 1_700_000_000 + Double(i))
            try await estate.store.addDrawer(Drawer(
                id: id, content: String(format: "content-%04d", i), parentNodeId: parent,
                addedBy: "retry-reads", filedAt: filedAt, eventTime: filedAt,
                embeddingModelID: "minilm-v6", udcCode: "001"), now: now)
            ids.append(id)
        }
        let corruptID = ids[5]
        let lastID = ids[count - 1]

        // Enrichment status lives in provenance bits 36-41; 1 is qid_pending.
        // Both drawers are marked pending, so the corrupt one would be in the
        // batch if the read decoded it.
        let statusMask: Int64 = 0x3F << 36
        let all = try await kit.allDrawers(in: handle)
        for id in [corruptID, lastID] {
            let drawer = try #require(all.first { $0.id == id })
            let pending = (drawer.provenance & ~statusMask)
                | (Int64(EnrichmentStatus.qidPending.rawValue) << 36)
            try await kit.updateEnrichmentStatus(
                in: handle, rowID: id, newProvenance: pending, changedBy: "test", now: now)
        }

        // Overwrite the stored lineageID below the kit's codec. Non-empty text
        // that is not a UUID is `corruptStoredValue` in `drawerFromRow`, which
        // the corpus scans skip.
        let updated = try await storage.rowStore.update(
            table: "drawers", values: ["lineageID": .text("not-a-uuid")],
            where: .eq(Column(table: "drawers", name: "id"), .text(corruptID)))
        #expect(updated == 1)
        // The corruption took: the full read no longer returns the row.
        let afterCorrupt = try await kit.allDrawers(in: handle)
        #expect(afterCorrupt.count == all.count - 1)
        #expect(!afterCorrupt.contains { $0.id == corruptID })

        let batch = try await kit.qidPendingDrawers(in: handle).map(\.id)
        #expect(batch == [lastID])
    }
}
