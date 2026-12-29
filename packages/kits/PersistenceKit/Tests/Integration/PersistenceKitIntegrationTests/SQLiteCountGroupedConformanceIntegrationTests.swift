import Foundation
import PersistenceKit
import PersistenceKitConformance
import PersistenceKitSQLite
import PersistenceKitTestSupport
import Testing

@Suite(.persistenceScratchDirectory)
struct SQLiteCountGroupedConformanceIntegrationTests {
    @Test func countGroupedFixtures() async throws {
        try await ConformanceRunner(backendName: "SQLite") {
            try SQLiteStorage(configuration: EstateConfiguration(
                estateID: UUID(), backend: .sqlite(url: PersistenceScratchDirectory.url("estate.sqlite"))))
        }.countGroupedFixtures()
    }
}
