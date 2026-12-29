import Foundation
import Testing
import LocusKit
import LocusKitSchemaMigrations
import PersistenceKit
import PersistenceKitSchemaMigrations

@Suite(.scratchDirectory)
struct LocusKitSchemaUpgradeLadderTests {
    @Test(arguments: [(22, [23, 24, 25]), (23, [24, 25]), (24, [25])])
    func upgradeHistoricalEstate(version: Int, hops: [Int]) async throws {
        let url = TestStorage.tempURL()
        let fixture = SchemaV24IndexDropIntegrationTests()
        try await fixture.withStorage(try fixture.sqlite(url)) { storage in
            try await storage.open(schema: historicalSchema(version: version))
            #expect(try await storage.currentSchemaVersion(for: "LocusKit") == version)
        }
        if version < 24 {
            for sql in fixture.legacyDDL(prefix: "") { _ = try fixture.sqliteSQL(url, sql, read: false) }
            #expect(try fixture.sqliteCatalog(url).contains("idx_drawers_span_debt"))
        }
        if version == 22 {
            #expect(try !fixture.sqliteCatalog(url).contains("idx_drawers_eventTime"))
        }
        #expect(try fixture.sqliteSQL(url,
            "SELECT name FROM pragma_table_info('snapshot_registry') WHERE name = 'physical_time'", read: true).isEmpty)
        try await fixture.withStorage(try fixture.sqlite(url)) { storage in
            let report = try await upgradeLocusKitSchema(storage: storage,
                admission: mintSchemaUpgradeAdmission(), resolveForeignKey: Resolver())
            #expect(report.storedVersion == version)
            #expect(report.reachedVersion == 25)
            #expect(report.hopsApplied == hops)
            #expect(report.identityBackfill == nil)
            #expect(try await storage.currentSchemaVersion(for: "LocusKit") == 25)
            let names = try fixture.sqliteCatalog(url)
            #expect(names.contains("idx_drawers_eventTime"))
            #expect(!names.contains("idx_drawers_span_debt"))
            #expect(try fixture.sqliteSQL(url,
                "SELECT name FROM pragma_table_info('snapshot_registry') WHERE name = 'physical_time'", read: true) == ["physical_time"])
        }
    }

    @Test func upgradeV10BackfillsIdentityOnce() async throws {
        let url = TestStorage.tempURL()
        let fixture = SchemaV24IndexDropIntegrationTests()
        try await fixture.withStorage(try fixture.sqlite(url)) { storage in
            try await storage.open(schema: schema10)
            _ = try await storage.rowStore.insert(table: "kg_facts", values: [
                "id": .text("00000000-0000-4000-8000-000000000001"),
                "subject": .text("sky"), "predicate": .text("is"), "object": .text("blue"),
                "sourceDrawerID": .text("mootx01"), "adjectiveBitmap": .bitmap(0),
                "operationalBitmap": .bitmap(0), "provenanceBitmap": .bitmap(0),
                "filedAt": .timestamp(Date(timeIntervalSince1970: 1_700_000_000)), "ext": .null,
            ])
        }
        try await fixture.withStorage(try fixture.sqlite(url)) { storage in
            let first = try await upgradeLocusKitSchema(storage: storage,
                admission: mintSchemaUpgradeAdmission(), resolveForeignKey: Resolver())
            #expect(first.storedVersion == 10)
            #expect(first.reachedVersion == 25)
            #expect(first.hopsApplied == [19, 20, 21, 22, 23, 24, 25])
            #expect(first.identityBackfill?.hostIdentities == 1)
            #expect(try await storage.currentSchemaVersion(for: "LocusKit") == 25)
            #expect(try fixture.sqliteSQL(url, "SELECT addedBy FROM kg_facts", read: true) == ["mootx01"])
            let before = try await storage.rowStore.query(table: "kg_facts", where: nil,
                orderBy: [], limit: nil, offset: nil).map(\.values)
            let second = try await upgradeLocusKitSchema(storage: storage,
                admission: mintSchemaUpgradeAdmission(), resolveForeignKey: Resolver())
            #expect(second.hopsApplied.isEmpty)
            #expect(second.identityBackfill == nil)
            let after = try await storage.rowStore.query(table: "kg_facts", where: nil,
                orderBy: [], limit: nil, offset: nil).map(\.values)
            #expect(after == before)
        }
    }

    @Test func repairCurrentEstateIsIdempotent() async throws {
        let url = TestStorage.tempURL()
        let fixture = SchemaV24IndexDropIntegrationTests()
        try await fixture.withStorage(try fixture.sqlite(url)) { storage in
            _ = try await DrawerStore(storage: storage, now: Date(timeIntervalSince1970: 1_700_000_000))
            try await fixture.seed(storage)
        }
        _ = try fixture.sqliteSQL(url, "DELETE FROM kg_facts", read: false)
        _ = try fixture.sqliteSQL(url, "DELETE FROM drawers WHERE id != '00000000-0000-4000-8000-000000000000'", read: false)
        let fingerprintHex = String(repeating: "2A", count: 32)
        _ = try fixture.sqliteSQL(url,
            "UPDATE drawers SET adjectiveBitmap = 64, content_fingerprint = X'\(fingerprintHex)'", read: false)
        try await fixture.withStorage(try fixture.sqlite(url)) { storage in
            let first = try await repairLocusKitAccessFields(storage: storage,
                admission: mintSchemaUpgradeAdmission(), now: Date(timeIntervalSince1970: 1_700_000_100))
            #expect(first.drawers == 1)
            let drawer = try #require(try await storage.rowStore.query(table: "drawers").first)
            #expect(drawer["content_fingerprint"] == .blob(Data(repeating: 42, count: 32)))
            let second = try await repairLocusKitAccessFields(storage: storage,
                admission: mintSchemaUpgradeAdmission(), now: Date(timeIntervalSince1970: 1_700_000_200))
            #expect(second.drawers == 0)
        }
    }
}
