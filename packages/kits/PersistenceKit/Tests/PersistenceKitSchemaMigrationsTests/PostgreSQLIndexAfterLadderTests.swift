import PersistenceKitSchemaMigrations
@testable import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import Foundation
import PersistenceKit
import Testing


@Suite("PostgreSQL: indices are created after the migration ladder")
struct PostgreSQLIndexAfterLadderTests {

    @Test(.freshPostgreSQLDatabase) func indexOverALadderColumnOpensOnAV1EstateAndSurvivesReopen() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        try await Self.resetFixture(in: url)
        let schema = PostgreSQLStorage.estateSchemaName

        let first = makeStorage(url)
        do {
            try await first.open(schema: Self.v1)
            _ = try await first.rowStore.insert(
                table: Self.table, values: ["content_id": .text("c1"), "payload": .text("p")])
        } catch {
            await first.close()
            throw error
        }
        await first.close()

        let upgraded = makeStorage(url)
        var openFailure: (any Error)?
        do {
            try await migrateSchema(of: upgraded, to: Self.v2(indices: [Self.indexDeclaration]), admission: mintSchemaUpgradeAdmission())
        } catch {
            openFailure = error
        }
        await upgraded.close()
        #expect(openFailure == nil,
                "opening v2 over a v1 estate must succeed: \(openFailure.map { "\($0)" } ?? "none")")

        let columns = try await PostgreSQLTestDatabase.strings("""
            SELECT column_name::text FROM information_schema.columns
            WHERE table_schema = '\(schema)' AND table_name = '\(Self.table)'
              AND column_name = 'operational_bitmap'
            """, in: url)
        #expect(columns == ["operational_bitmap"], "the 1->2 hop added operational_bitmap")

        let indexDefs = try await PostgreSQLTestDatabase.strings("""
            SELECT indexdef FROM pg_indexes
            WHERE schemaname = '\(schema)' AND indexname = '\(Self.indexName)'
            """, in: url)
        #expect(indexDefs.count == 1, "the declared index exists after open: \(indexDefs)")
        #expect(indexDefs.first?.contains("operational_bitmap") == true,
                "the index definition names the new column: \(indexDefs)")

        let kept = try? await PostgreSQLTestDatabase.strings("""
            SELECT "content_id"::text || '|' || "operational_bitmap"::text
            FROM "\(schema)"."\(Self.table)" ORDER BY 1
            """, in: url)
        #expect(kept == ["c1|0"], "the v1 row survives the hop with the default bitmap")

        let reopened = makeStorage(url)
        var reopenFailure: (any Error)?
        do {
            try await reopened.open(schema: Self.v2(indices: [Self.indexDeclaration]))
        } catch {
            reopenFailure = error
        }
        await reopened.close()
        #expect(reopenFailure == nil,
                "the index-only hop must succeed: \(reopenFailure.map { "\($0)" } ?? "none")")

        let reopenDefs = try await PostgreSQLTestDatabase.strings("""
            SELECT indexdef FROM pg_indexes
            WHERE schemaname = '\(schema)' AND indexname = '\(Self.indexName)'
            """, in: url)
        #expect(reopenDefs.count == 1, "the index is still present after a reopen: \(reopenDefs)")
    }

    @Test(.freshPostgreSQLDatabase) func indexOnlyHopCreatesTheDeclaredIndex() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        try await Self.resetFixture(in: url)
        let schema = PostgreSQLStorage.estateSchemaName

        let first = makeStorage(url)
        do {
            try await first.open(schema: Self.v2())
        } catch {
            await first.close()
            throw error
        }
        await first.close()

        let second = makeStorage(url)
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

        let indexDefs = try await PostgreSQLTestDatabase.strings("""
            SELECT indexdef FROM pg_indexes
            WHERE schemaname = '\(schema)' AND indexname = '\(Self.indexName)'
            """, in: url)
        #expect(indexDefs.count == 1, "the hop creates the declared index: \(indexDefs)")
    }
}
