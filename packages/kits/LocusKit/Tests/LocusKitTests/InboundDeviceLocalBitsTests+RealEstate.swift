// InboundDeviceLocalBitsTests+RealEstate.swift
// InboundDeviceLocalBitsTests: on a real estate, a peer's bit 27 arrives clear and leaves span-encode debt here.

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import LocusKit

extension InboundDeviceLocalBitsTests {
    // MARK: Real estate (bit 27 → span-encode debt)

    private func store() async throws -> (DrawerStore, any Storage, URL) {
        let url = TestStorage.tempURL()
        let storage = TestStorage.sqlite(url)
        return (try await DrawerStore(storage: storage, now: now), storage, url)
    }

    @Test("a drawer arriving with the peer's bit 27 is owed span encoding here, on both write paths")
    func peerSpanIndexedDrawerIsOwedHere() async throws {
        // Device A encoded and extracted the drawer: bits 27, 28 and 29 are set there.
        let (storeA, storageA, urlA) = try await store()
        let id = TestStorage.tid("synced")
        try await storeA.addDrawer(Drawer(id: id, content: "span content that A encoded",
            parentNodeId: "test-parent", addedBy: "bilby", filedAt: now, embeddingModelID: "minilm-v6"), now: now)
        _ = try await storeA.setSpanIndexed(drawerId: id, now: now)
        _ = try await storeA.setFactsExtracted(drawerId: id, now: now)
        var synced = try #require(try await storageA.rowStore.query(
            table: "drawers", where: .eq(Column(table: "drawers", name: "id"), .text(id)),
            orderBy: [], limit: 1, offset: nil).first).values
        // Generated columns are derived on write; a synced record never carries them.
        for key in synced.keys where key.hasPrefix("g_") { synced[key] = nil }
        let sent: Int64
        switch synced["operationalBitmap"] { case .bitmap(let v)?, .int(let v)?: sent = v; default: sent = 0 }
        #expect(sent & DrawerFeatureFlags.spanIndexed.rawValue != 0, "the peer's record carries bit 27")
        synced["operationalBitmap"] = .bitmap(sent | Self.mask)

        for path in ["upsertSync", "insertSync"] {
            let (storeB, storageB, urlB) = try await store()
            #expect(try await storeB.spanIndexDebtBatch(limit: 10).isEmpty)
            let seam = SensitivityFilteredStorage(wrapping: storageB, now: TestInstant.clock)
            if path == "upsertSync" {
                _ = try await seam.rowStore.upsertSync(table: "drawers", values: synced, conflictColumns: ["id"])
            } else {
                _ = try await seam.rowStore.insertSync(table: "drawers", values: synced)
            }
            let arrived = try #require(try await storeB.getDrawers(ids: [id]).first)
            #expect(arrived.operationalBitmap & Self.mask == 0, "\(path): bits 27-29 arrive clear")
            #expect(arrived.operationalBitmap & ~Self.mask == sent & ~Self.mask, "\(path): every other bit kept")
            #expect(try await storeB.spanIndexDebtBatch(limit: 10).map(\.id) == [id],
                    "\(path): the span-encode duty encodes it here")
            #expect(try await storeB.countFactExtractionDebt() == 1, "\(path): extraction is owed here")

            // This device encodes it; the same record arriving again keeps that.
            _ = try await storeB.setSpanIndexed(drawerId: id, now: now)
            _ = try await seam.rowStore.upsertSync(table: "drawers", values: synced, conflictColumns: ["id"])
            #expect(try await storeB.spanIndexDebtBatch(limit: 10).isEmpty, "\(path): same content keeps this device's bit 27")
        }
    }
}
