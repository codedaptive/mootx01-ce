#if os(macOS)
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations
import Testing
@testable import mootx01

@Suite("SSC facts production step resumes debt", .sharesProcessEnvironment, .quietOutput)
struct SSCFactsRouteResumeTests {
    @Test(arguments: [UpgradeCommand.EstateRoute.estateOnly, .alreadyCurrent])
    func resumesKeywordReindexOnEachRoute(route: UpgradeCommand.EstateRoute) async throws {
        let root = FileManager.default.temporaryDirectory
            .appendingPathComponent("ssc-route-resume-\(UUID().uuidString)", isDirectory: true)
        defer { try? FileManager.default.removeItem(at: root) }
        let home = root.appendingPathComponent("home", isDirectory: true)
        let directory = root.appendingPathComponent("estate", isDirectory: true)
        try FileManager.default.createDirectory(at: home, withIntermediateDirectories: true)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        let estate = EstateRecord(name: "test", directory: directory, kind: .transient)
        let now = Date(timeIntervalSince1970: 1_800_000_000)
        let configuration = EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: estate.databaseURL, busyTimeout: 5.0))
        _ = try await UpgradeCommand.matrixRecordsUpgrade(
            configuration: configuration, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            admission: mintSchemaUpgradeAdmission(), now: now)

        let file = UpgradeCommand.sscDebtLedger(for: estate).fileURL
        try Data(#"{"owed":{"ssc-facts-backfill":["keyword-reindex"]},"version":1}"#.utf8).write(to: file)
        let command = UpgradeCommand()
        let first = try await MultiEstateMountCLI.capturingOutput {
            try await command.performEstateStep(.sscFactsBackfill, route: route, estate: estate,
                                               home: home, provideKey: nil, now: now)
        }.stdout
        #expect(first.contains("  ↻ ssc facts: an earlier upgrade stopped before this step finished; the work it owed runs now"))
        #expect(first.contains("  … ssc facts: no drawer gained facts this run; rebuilding the keyword (BM25) documents of every indexed drawer, as the earlier upgrade owed; no vector is re-embedded"))
        #expect(first.split(separator: "\n").contains { $0.hasPrefix("  ✓ ssc facts: 0 drawer(s) written; ") })
        #expect(!FileManager.default.fileExists(atPath: file.path))

        let second = try await MultiEstateMountCLI.capturingOutput {
            try await command.performEstateStep(.sscFactsBackfill, route: route, estate: estate,
                                               home: home, provideKey: nil, now: now)
        }.stdout
        #expect(second.contains("  ✓ ssc facts: every drawer already carries its facts"))
        #expect(!second.contains("↻ ssc facts"))
        #expect(!second.contains("rebuilding the keyword"))
        #expect(!FileManager.default.fileExists(atPath: file.path))
    }
}
#endif
