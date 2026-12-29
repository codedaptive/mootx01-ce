#if os(macOS)
import Foundation
@_spi(Testing) import GeniusLocusKit
import Mootx01TestSupport
import Testing
@testable import MootInstallerCore
@testable import mootx01

@Suite("Install adopts flat estate", .sharesProcessEnvironment, .quietOutput)
struct InstallAdoptsFlatEstateTests {
    @Test
    func catalogAfterUpgradeEstateStepsAdoptsFlatEstate() async throws {
        try await UpgradeSchemaStepOrderTests.withRegisteredEstate(.reserve12Fixture) { fixture, _ in
            let root = FileManager.default.temporaryDirectory
                .appendingPathComponent("install-flat-estate-\(UUID().uuidString)", isDirectory: true)
            defer { try? FileManager.default.removeItem(at: root) }
            let config = root.appendingPathComponent("config", isDirectory: true)
            let home = FileManager.default.homeDirectoryForCurrentUser
            try FileManager.default.createDirectory(at: config, withIntermediateDirectories: true)
            let flat = config.appendingPathComponent("estate.sqlite")
            try FileManager.default.copyItem(at: fixture.databaseURL, to: flat)
            let original = try Data(contentsOf: flat)
            #expect(original.prefix(16) == Data("SQLite format 3\0".utf8))
            #expect(original[20] == 12)

            try await EstateCatalog.$scopedConfigurationDirectory.withValue(config) {
                try await LaunchAgent.$launchctlExecutor.withValue(launchctlAbsent) {
                    let catalog = try await InstallCommand.catalogAfterUpgradeEstateSteps(
                        home: home, now: Date(timeIntervalSince1970: 1_700_000_000.123))
                    let record = try #require(catalog.record(named: "default"))
                    #expect(record.databaseURL.standardizedFileURL ==
                        config.appendingPathComponent("databases/default/estate.sqlite").standardizedFileURL)
                    #expect(!FileManager.default.fileExists(atPath: flat.path))
                    #expect(try Data(contentsOf: record.databaseURL) == original)
                }
            }
        }
    }
}
#endif
