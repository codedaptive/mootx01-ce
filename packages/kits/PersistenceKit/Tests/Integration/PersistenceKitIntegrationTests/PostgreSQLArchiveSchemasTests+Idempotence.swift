@testable import PersistenceKitSchemaMigrations
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import Foundation
import PersistenceKit
import Testing

extension PostgreSQLArchiveSchemasTests {
    @Test(.freshPostgreSQLDatabase) func archiveIsIdempotent() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        try await PostgreSQLTestDatabase.withStatements(in: url) { read in
            try await createItems(read, schema: Self.oldFormSimple, labels: ["alpha", "beta"])

            let first = try await archive(url)
            #expect(!first.isEmpty, "the first run moves the schema's relations")
            let manifestBefore = try await manifestRows(read)
            let items = try await archivedName(read, Self.oldFormSimple, "items")

            let second = try await archive(url)

            #expect(second.isEmpty, "a second run moves nothing: \(second)")
            #expect(try await manifestRows(read) == manifestBefore, "the manifest is unchanged")
            #expect(try await read("SELECT \"label\" FROM \(inArchive(items)) ORDER BY \"label\"") == ["alpha", "beta"],
                    "the archived rows are still there")
        }
    }
}
