import Foundation
import PersistenceKit
import PersistenceKitConformance
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import Testing

struct PostgreSQLCountGroupedConformanceIntegrationTests {
    @Test(.freshPostgreSQLDatabase) func countGroupedFixtures() async throws {
        let url = try #require(PostgreSQLTestDatabase.url)
        try await ConformanceRunner(backendName: "PostgreSQL") {
            PostgreSQLStorage(configuration: EstateConfiguration(
                estateID: UUID(), backend: .postgresql(connectionString: url, poolSize: 2)))
        }.countGroupedFixtures()
    }
}
