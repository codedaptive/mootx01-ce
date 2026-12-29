// KGFactStoreTests+IsolationAndReopen.swift
// KGFactStoreTests: KGFact writes leave drawers and tunnels alone, and survive a re-open.

import Foundation
import SQLite3
import Testing
import SubstrateTypes
@testable import LocusKit

extension KGFactStoreTests {
    // MARK: - Table isolation

    /// KGFact writes live in their own table; adding a fact must not
    /// affect the `drawers` or `tunnels` surfaces and vice versa.
    @Test("KGFact ops do not affect drawers or tunnels")
    func tableIsolation() async throws {
        let (store, url) = try await makeStore()

        // The drawer is built with the default operationalBitmap of 0.
        let drawer = Drawer(
            id: TestStorage.tid("drawer-1"),
            content: "hello",
            parentNodeId: "test-parent",
            addedBy: "bilby",
            filedAt: t(1_000),
            embeddingModelID: "minilm-v6",
            operationalBitmap: 0
        )
        try await store.addDrawer(drawer, now: TestInstant.now)

        let tunnel = Tunnel(
            id: "tunnel-1",
            sourceWing: "wing-a",
            sourceRoom: "room-a",
            targetWing: "wing-b",
            targetRoom: "room-b",
            label: "references",
            addedBy: "bilby",
            filedAt: t(2_000)
        )
        try await store.addTunnel(tunnel)

        try await store.addKGFact(sampleFact(id: "f-iso"))

        #expect(try await store.getDrawer(id: TestStorage.tid("drawer-1")) == drawer)
        #expect(try await store.getTunnel(id: "tunnel-1") == tunnel)
        #expect(try await store.allDrawers().count == 1)
        #expect(try await store.tunnelsFrom(wing: "wing-a").count == 1)
        #expect(try await store.kgFacts(forDrawerID: TestStorage.tid("d1")).count == 1)
    }

    // MARK: - Persistence across re-open

    /// Closing the store and re-opening the same database file
    /// preserves previously-written facts. `CREATE TABLE IF NOT
    /// EXISTS` is the idempotency guard; this test pins the
    /// behaviour so a future migration cannot regress it.
    @Test("idempotent re-open preserves previously-written facts")
    func idempotentReopen() async throws {
        let url = makeTempURL()
        let f = sampleFact(id: "f-persist", operationalBitmap: 0x3211)
        do {
            let store1 = try await DrawerStore(storage: TestStorage.sqlite(url), now: TestInstant.now)
            try await store1.addKGFact(f)
            _ = store1   // keep alive until end of scope
        }
        let store2 = try await DrawerStore(storage: TestStorage.sqlite(url), now: TestInstant.now)
        let loaded = try await store2.getKGFact(id: f.id)
        #expect(loaded == f)
    }
}
