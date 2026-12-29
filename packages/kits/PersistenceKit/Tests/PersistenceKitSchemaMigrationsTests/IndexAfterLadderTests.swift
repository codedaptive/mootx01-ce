import PersistenceKitSchemaMigrations
import Foundation
import PersistenceKit
@testable import PersistenceKitSQLite
import SQLite3
import Testing
import PersistenceKitTestSupport

@Suite("SQLite: indices are created after the migration ladder", .persistenceScratchDirectory)
struct IndexAfterLadderTests {

    @Test("the 1->2 hop runs before the declared index exists, and the index exists after the ladder")
    func indexIsNotCreatedUntilTheLadderHasRun() async throws {
        let url = try Self.estateFile()
        let first = try Self.storage(url)
        do {
            try await first.open(schema: Self.v1)
            _ = try await first.rowStore.insert(
                table: Self.table, values: ["content_id": .text("c1"), "payload": .text("p")])
        } catch {
            await first.close()
            throw error
        }
        await first.close()

        let upgraded = try Self.storage(url)
        var openFailure: (any Error)?
        do {
            try await migrateSchema(of: upgraded, to: Self.v2(indices: [Self.indexDeclaration], probing: true), admission: mintSchemaUpgradeAdmission())
        } catch {
            openFailure = error
        }
        await upgraded.close()

        #expect(openFailure == nil,
                "opening v2 over a v1 estate must succeed: \(openFailure.map { "\($0)" } ?? "none")")
        #expect(try Self.strings("SELECT \"n\" FROM \"\(Self.probeTable)\"", in: url) == ["0"],
                "the 1->2 hop must see no index named \(Self.indexName): the index is created after the ladder")
        let ddl = try Self.indexSQL(in: url)
        #expect(ddl.count == 1, "the declared index exists after open: \(ddl)")
        #expect(ddl.first?.contains("operational_bitmap") == true, "the index DDL names the new column: \(ddl)")
        #expect(try Self.columnNamed("operational_bitmap", in: url) == ["operational_bitmap"],
                "the 1->2 hop added operational_bitmap")
    }


    @Test("an index-only hop creates an index the first open did not declare")
    func indexOnlyHopCreatesTheDeclaredIndex() async throws {
        let url = try Self.estateFile()
        let first = try Self.storage(url)
        do {
            try await first.open(schema: Self.v2())
        } catch {
            await first.close()
            throw error
        }
        await first.close()
        #expect(try Self.indexSQL(in: url).isEmpty, "the first open declared no index")

        let second = try Self.storage(url)
        var reopenFailure: (any Error)?
        do {
            let target = SchemaDeclaration(
                kitID: Self.kitID, version: 3, tables: Self.v2().tables, indices: [Self.indexDeclaration],
                migrations: [Migration(fromVersion: 2, toVersion: 3, operations: [])])
            try await migrateSchema(of: second, to: target, admission: mintSchemaUpgradeAdmission())
        } catch {
            reopenFailure = error
        }
        await second.close()

        #expect(reopenFailure == nil,
                "the index-only hop must succeed: \(reopenFailure.map { "\($0)" } ?? "none")")
        let ddl = try Self.indexSQL(in: url)
        #expect(ddl.count == 1, "the hop creates the declared index: \(ddl)")
        #expect(ddl.first?.contains("operational_bitmap") == true, "the index DDL names the new column: \(ddl)")
    }


    @Test("a fresh estate opened at version 2 has the column and the declared index")
    func freshEstateAtVersionTwoHasColumnAndIndex() async throws {
        let url = try Self.estateFile()
        let storage = try Self.storage(url)
        do {
            try await storage.open(schema: Self.v2(indices: [Self.indexDeclaration]))
        } catch {
            await storage.close()
            throw error
        }
        await storage.close()

        #expect(try Self.columnNamed("operational_bitmap", in: url) == ["operational_bitmap"])
        let ddl = try Self.indexSQL(in: url)
        #expect(ddl.count == 1, "the fresh estate carries the declared index: \(ddl)")
        #expect(ddl.first?.contains("operational_bitmap") == true, "the index DDL names the new column: \(ddl)")
    }
}
