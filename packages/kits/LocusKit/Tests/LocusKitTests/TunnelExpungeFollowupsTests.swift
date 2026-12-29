// TunnelExpungeFollowupsTests.swift
//
// One tunnel stamp for every tunnel writer; tunnel capture returns the
// stored tunnel; the expunge reads its lineage inside its transaction; a
// sibling without a UUID id does not block an erase; and the orphan seal
// is one transaction (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Receiver, The
// local tunnel writers; LOCUSKIT_SPEC § 5 B-8a and B-8b).

import Foundation
import Testing
import PersistenceKit
import SubstrateTypes
@testable import LocusKit

@Suite("Tunnel stamp and expunge follow-ups", .scratchDirectory)
struct TunnelExpungeFollowupsTests {

    let now = Date(timeIntervalSince1970: 1_790_000_000)

    func drawer(_ id: String = UUID().uuidString, content: String = "content",
                adjective: Int64 = 0, operational: Int64 = 0, lineage: UUID = UUID()) -> Drawer {
        Drawer(id: id, content: content, parentNodeId: "test-parent", addedBy: "test-agent", filedAt: now,
               embeddingModelID: "minilm-v6", adjectiveBitmap: adjective, operationalBitmap: operational,
               lineageID: lineage)
    }

    /// Write `values` straight onto drawer `id`'s row, as a foreign or corrupt
    /// write would.
    func overwrite(_ storage: any Storage, _ id: String, _ values: [String: TypedValue]) async throws {
        _ = try await storage.rowStore.update(table: "drawers", values: values,
            where: .eq(Column(table: "drawers", name: "id"), .text(id)))
    }

    func row(_ storage: any Storage, _ id: String) async throws -> StorageRow {
        try #require(try await storage.rowStore.query(table: "drawers",
            where: .eq(Column(table: "drawers", name: "id"), .text(id))).first, "\(id): no row")
    }

    /// Tunnel capture returns the tunnel as stored, stamp included.
    @Test("tunnel capture returns the stored tunnel, with the tier stamped from its endpoint drawers")
    func captureReturnsTheStampedTunnel() async throws {
        let url = TestStorage.tempURL()
        let estate = try await Estate.create(storage: TestStorage.sqlite(url),
                                             owner: OwnerCredentials(ownerIdentifier: "tunnel-owner"), now: now)
        let secret = try await estate.capture(CaptureFrame(content: "a secret drawer", channel: .typed,
            room: "tiers", latticeAnchor: LatticeAnchor(udcCode: "004"), addedBy: "test-agent",
            embeddingModelID: "minilm-v6", sensitivity: .secret), now: now).id
        let captured = try await estate.capture(TunnelCaptureFrame(
            sourceWing: "w", sourceRoom: "r", targetWing: "w", targetRoom: "r2",
            label: "references", addedBy: "test-agent", targetDrawerId: secret), now: now)
        #expect(captured.adjectiveBitmap >> 6 & 63 == 48, "the returned tunnel carries the stamp")
        let stored = try #require(try await estate._peekTunnel(id: captured.id))
        // The stored row's access fields are the returned ones. (`filedAt`
        // round-trips through ISO8601 text, so the claim is the access
        // fields, not whole-value equality.)
        #expect(captured.id == stored.id)
        #expect(captured.adjectiveBitmap == stored.adjectiveBitmap, "the returned tunnel carries the stored tier")
        #expect(captured.operationalBitmap == stored.operationalBitmap)
        #expect(captured.provenanceBitmap == stored.provenanceBitmap)
    }
}
