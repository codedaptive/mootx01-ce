import Foundation
import PersistenceKit
import SubstrateTypes
import Testing
@testable import LocusKit

extension DrawerStoreTests {
    @Test("first open: audit event estate uuid matches manifest estate uuid")
    func firstOpenAuditEstateUuidMatchesManifest() async throws {
        // The estate uuid stamped into audit events on a fresh estate must equal the
        // manifest estate_uuid. init populates the manifest before it resolves
        // estateUuid; if the order were reversed, first-session audit events would be
        // sealed under a different estate identity.
        let (store, url) = try await makeStore()
        let d = sampleDrawer()
        try await store.addDrawer(d, now: TestInstant.now)
        let manifest = try await store.readManifest()
        let manifestUUID = try #require(UUID(uuidString: manifest.estateUUID))
        let rowID = try #require(UUID(uuidString: d.id))
        let events = try await store.auditEventsForRow(rowID)
        #expect(!events.isEmpty)
        #expect(events.first?.estateUuid == manifestUUID)
    }

    // MARK: - Meta surface

    @Test("setMeta + getMeta round-trip")
    func setGetMeta() async throws {
        let (store, url) = try await makeStore()
        try await store.setMeta(key: "schemaVersion", value: "1")
        #expect(try await store.getMeta(key: "schemaVersion") == "1")
    }

    @Test("setMeta is upsert — overwrites existing key")
    func setMetaUpsert() async throws {
        let (store, url) = try await makeStore()
        try await store.setMeta(key: "k", value: "first")
        try await store.setMeta(key: "k", value: "second")
        #expect(try await store.getMeta(key: "k") == "second")
    }

    @Test("getMeta returns nil for unknown key")
    func getMetaMiss() async throws {
        let (store, url) = try await makeStore()
        #expect(try await store.getMeta(key: "nope") == nil)
    }

    // MARK: - Persistence across instance lifecycles

    @Test("re-opening a closed store reads back data")
    func reopenStoreReadsData() async throws {
        let url = makeTempURL()
        let d = sampleDrawer()
        do {
            let first = try await DrawerStore(storage: TestStorage.sqlite(url), now: TestInstant.now)
            try await first.addDrawer(d, now: TestInstant.now)
            try await first.setMeta(key: "schemaVersion", value: "1")
            // first goes out of scope here; deinit closes the SQLite handle.
        }
        let second = try await DrawerStore(storage: TestStorage.sqlite(url), now: TestInstant.now)
        #expect(try await second.getDrawer(id: d.id) == d)
        #expect(try await second.getMeta(key: "schemaVersion") == "1")
    }
}
