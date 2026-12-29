// Twin: upgrade_chain_steps.rs
#if os(macOS)
import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import Mootx01TestSupport
import Testing
@testable import MootInstallerCore
@testable import mootx01

@Suite("Upgrade chain steps", .sharesProcessEnvironment, .quietOutput)
struct UpgradeChainStepsTests {
    enum Row: String, Sendable, CaseIterable { case geometry, chain, manifestRefresh, refusedAdmission }

    @Test(arguments: Row.allCases)
    func upgradeRunsGeometryChainAndManifestRefreshUnderTheAdmission(_ row: Row) async throws {
        let shape: UpgradeSchemaStepOrderTests.Shape = row == .geometry || row == .refusedAdmission
            ? .reserve12Fixture : .healthyCurrent
        try await UpgradeSchemaStepOrderTests.withRegisteredEstate(shape) { record, home in
            if row == .geometry || row == .refusedAdmission {
                try await Self.provisionReserve12(record.databaseURL)
            }
            try Self.historicalStamp(record.databaseURL, future: row == .refusedAdmission)
            if row == .geometry || row == .refusedAdmission {
                try #require(try Data(contentsOf: record.databaseURL)[20] == 12)
            }
            let before = try Self.storedFormat(record.databaseURL)
            if row == .refusedAdmission {
                #expect(before.0 == 9)
                #expect(before.1 == 9)
            } else {
                #expect(before.0 == 1)
                #expect(before.1 == 18)
            }
            if row == .manifestRefresh {
                try FileManager.default.removeItem(at: record.manifestURL)
            }
            let command = try UpgradeCommand.parse(["--backfill-only", "--db", UpgradeSchemaStepOrderTests.estateName])
            let log = UpgradeSchemaStepOrderTests.OperationLog()
            try await LaunchAgent.$launchctlExecutor.withValue(launchctlAbsent) {
                try await UpgradeCommand.$schemaStepRecorder.withValue({ log.append($0) }) {
                    var refusal: GLKMigrationCatalogError?
                    do {
                        for step in [UpgradeCommand.EstateStep.schema, .matrixRecords] {
                            try await command.performEstateStep(step, route: .estateOnly, estate: record,
                                home: home, provideKey: nil, now: Date(timeIntervalSince1970: 1_700_000_000.123))
                        }
                    } catch let error as GLKMigrationCatalogError {
                        if row != .refusedAdmission { throw error }
                        refusal = error
                    }
                    if row == .refusedAdmission {
                        #expect(refusal == .unsupportedFuture(
                            found: EstateFormatVersion(major: 9, minor: 9),
                            current: EstateFormatVersion(major: 1, minor: 19)))
                    }
                    if row == .manifestRefresh {
                        try await command.performEstateStep(.refreshManifest, route: .estateOnly, estate: record,
                            home: home, provideKey: nil, now: Date(timeIntervalSince1970: 1_700_000_000.123))
                    }
                }
            }
            if row == .refusedAdmission {
                #expect(try Data(contentsOf: record.databaseURL)[20] == 12)
            } else if row == .geometry {
                #expect(try Data(contentsOf: record.databaseURL)[20] == 0)
            } else {
                let format = try Self.storedFormat(record.databaseURL)
                #expect(format.0 == 1)
                #expect(format.1 == 19)
                let schema = try #require(log.recorded.firstIndex(of: .schemaOpen))
                let migration = try #require(log.recorded.firstIndex(of: .migrationChain))
                #expect(schema < migration)
                if row == .manifestRefresh {
                    let manifest = try EstateCatalog.readManifest(of: record)
                    #expect(manifest.formatVersion == EstateFormatVersion(major: 1, minor: 19))
                    let refresh = try #require(log.recorded.firstIndex(of: .manifestRefresh))
                    #expect(migration < refresh)
                }
            }
        }
    }
}
#endif
