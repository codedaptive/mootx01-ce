// Twin: upgrade_palace_reimport_after_backfill.rs
#if os(macOS)
import Foundation
import Mootx01TestSupport
import Testing
@testable import MootInstallerCore
@testable import mootx01

@Suite("Palace re-import after upgrade backfill", .sharesProcessEnvironment, .quietOutput)
struct UpgradePalaceReimportAfterBackfillTests {
    @Test
    func reimportAfterUpgradeBackfillFilesZeroDuplicates() async throws {
        try await UpgradeSchemaStepOrderTests.withRegisteredEstate(.healthyCurrent) { record, home in
            let palace = try Self.palace(at: record.directory.deletingLastPathComponent())
            try await Self.importPalace(palace, into: record)
            #expect(try Self.count(record.databaseURL) == 5)
            #expect(try Self.count(record.databaseURL, "foreignSourceKey = 'drawer_alpha_0001'") == 3)
            _ = try Self.execute(record.databaseURL, Self.fixtureSQL("UpgradePalaceDowngrade.sql"))
            #expect(try Self.scalar(record.databaseURL, "SELECT version FROM _storagekit_migrations WHERE kit_id = 'LocusKit'") == 10)
            #expect(try Self.count(record.databaseURL, "sourceDrawerID = 'drawer_alpha_0001'") == 3)

            let command = try UpgradeCommand.parse(["--backfill-only", "--db", UpgradeSchemaStepOrderTests.estateName])
            let log = UpgradeSchemaStepOrderTests.OperationLog()
            try await LaunchAgent.$launchctlExecutor.withValue(launchctlAbsent) {
                try await UpgradeCommand.$schemaStepRecorder.withValue({ log.append($0) }) {
                    try await command.performEstateStep(.schema, route: .estateOnly, estate: record,
                        home: home, provideKey: nil, now: Self.now)
                }
            }
            #expect(log.recorded.contains(.locusKitUpgrade))
            #expect(try Self.count(record.databaseURL,
                "foreignSourceKey = 'drawer_alpha_0001' AND sourceDrawerID = ''") == 3)
            #expect(try Self.count(record.databaseURL) == 5)

            try await Self.importPalace(palace, into: record)
            #expect(try Self.count(record.databaseURL) == 5)
            #expect(try Self.count(record.databaseURL,
                "subject = 'fleet' AND predicate = 'works_with' AND object = 'skippy'") == 1)
            try await Self.importPalace(palace, into: record)
            #expect(try Self.count(record.databaseURL) == 5)
        }
    }
}
#endif
