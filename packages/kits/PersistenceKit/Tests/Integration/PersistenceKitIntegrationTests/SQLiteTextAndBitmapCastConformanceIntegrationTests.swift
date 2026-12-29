import Foundation
import PersistenceKit
import PersistenceKitConformance
import PersistenceKitSQLite
import PersistenceKitTestSupport
import Testing

@Suite(.persistenceScratchDirectory)
struct SQLiteTextAndBitmapCastConformanceIntegrationTests {
    private func makeRunner() -> ConformanceRunner {
        ConformanceRunner(backendName: "SQLite") {
            try SQLiteStorage(configuration: EstateConfiguration(
                estateID: UUID(), backend: .sqlite(url: PersistenceScratchDirectory.url("estate.sqlite"))))
        }
    }

    @Test func textPredicateFixtures() async throws {
        try await makeRunner().textPredicateFixtures()
    }

    @Test func bitmapCastFixtures() async throws {
        try await makeRunner().bitmapCastFixtures()
    }
}
