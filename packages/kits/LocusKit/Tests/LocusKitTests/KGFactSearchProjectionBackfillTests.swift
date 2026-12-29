import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing

struct KGFactSearchProjectionBackfillTests {
    @Test
    func uuidTypedFactProjectsAndUpdatesByUppercaseIdentity() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        _ = try await DrawerStore(storage: storage, now: now)
        let id = try #require(UUID(uuidString: "0F8E2A44-1111-4222-8333-444444444444"))
        let subject = try #require(UUID(uuidString: "3F8E2A44-1111-4222-8333-444444444444"))
        _ = try await storage.rowStore.insert(table: "kg_facts", values: [
            "id": .uuid(id), "subject": .uuid(subject), "predicate": .text("p"), "object": .text("o"),
            "sourceDrawerID": .text(""), "adjectiveBitmap": .bitmap(0), "operationalBitmap": .bitmap(0),
            "provenanceBitmap": .bitmap(0), "filedAt": .timestamp(now),
            "searchProjection": .text(""), "searchProjectionVersion": .text("")
        ])
        let report = try await KGFactSearchProjectionBackfill.run(
            storage: storage, buildProjection: { "\($0)|\($1)|\($2)" }, projectionVersion: "v-test", now: now)
        #expect(report.updated == 1)
        let rows = try await storage.rowStore.query(table: "kg_facts")
        let row = try #require(rows.first { $0["id"] == .uuid(id) })
        #expect(row["searchProjection"] == .text("3F8E2A44-1111-4222-8333-444444444444|p|o"))
        #expect(row["searchProjectionVersion"] == .text("v-test"))
        await storage.close()
    }
}
