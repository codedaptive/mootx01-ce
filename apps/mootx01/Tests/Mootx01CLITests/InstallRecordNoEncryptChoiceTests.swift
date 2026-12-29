#if os(macOS)
import Foundation
import Testing
import GeniusLocusKitSchemaMigrations
@_spi(Testing) import GeniusLocusKit
@testable import mootx01

@Suite("install --no-encrypt records the choice only outside the install tree")
struct InstallRecordNoEncryptChoiceTests {
    enum Row: String, CaseIterable, Sendable {
        case insideTree, outsideTree, pending, offAbsent, offEmpty, unreadableManifest
    }

    @Test("refused inside the tree, recorded outside it, an off declaration kept, an unreadable manifest refused", arguments: Row.allCases)
    func recordNoEncryptChoice(_ row: Row) throws {
        let scratch = try InstallTreeScratchHome()
        defer { scratch.tearDown() }
        let now = Date(timeIntervalSince1970: 1_790_000_000)

        switch row {
        case .insideTree:
            let directory = scratch.tree + "/est/work"
            let record = EstateRecord(name: "work", directory: URL(fileURLWithPath: directory, isDirectory: true))
            let error = #expect(throws: EstateCatalogError.self) {
                try EstateCatalog.$scopedInstallTreeHome.withValue(scratch.home) {
                    try InstallCommand.recordNoEncryptChoice(estate: record, now: now)
                }
            }
            #expect(error?.description
                == "refused: \(directory) is inside \(scratch.tree), which uninstall removes; choose a path outside it")
            #expect(!FileManager.default.fileExists(atPath: directory))
        case .outsideTree:
            let record = EstateRecord(name: "work", directory: scratch.directory("elsewhere/work"))
            let lines = try EstateCatalog.$scopedInstallTreeHome.withValue(scratch.home) {
                try InstallCommand.recordNoEncryptChoice(estate: record, now: now)
            }
            #expect(lines == [
                "Estate encryption: DISABLED (--no-encrypt). The estate will be stored unencrypted.",
                "  Run `mootx01 upgrade` at any time to encrypt it.",
            ])
            #expect(try EstateCatalog.readManifest(of: record).encryption == .plaintext)
        case .pending:
            let record = EstateRecord(name: "work", directory: scratch.directory("elsewhere/work"))
            let lines = try EstateCatalog.$scopedInstallTreeHome.withValue(scratch.home) {
                try InstallCommand.recordNoEncryptChoice(
                    estate: record, now: now, refresh: { _, _, _, _, _ in .pending })
            }
            #expect(lines == [
                "Estate encryption: the --no-encrypt choice was not recorded: a key is held for this estate, so its encryption is pending.",
                "  Run `mootx01 upgrade` to encrypt it.",
            ])
        case .offAbsent, .offEmpty:
            let record = EstateRecord(name: "work", directory: scratch.directory("elsewhere/work"))
            try writeDeclaration(for: record, encryption: .off, format: .current)
            if row == .offEmpty { try Data().write(to: record.databaseURL) }
            let before = try Data(contentsOf: record.manifestURL)
            let lines = try EstateCatalog.$scopedInstallTreeHome.withValue(scratch.home) {
                try InstallCommand.recordNoEncryptChoice(estate: record, now: now)
            }
            #expect(try EstateCatalog.readManifest(of: record).encryption == .off)
            #expect(try Data(contentsOf: record.manifestURL) == before)
            #expect(lines == ["Estate encryption: OFF (recorded in estate.json); the new estate will be created UNENCRYPTED."])
        case .unreadableManifest:
            let record = EstateRecord(name: "work", directory: scratch.directory("elsewhere/work"))
            try FileManager.default.createDirectory(at: record.directory, withIntermediateDirectories: true)
            try Data("not json".utf8).write(to: record.manifestURL)
            let error = #expect(throws: EstateCatalogError.self) {
                try EstateCatalog.$scopedInstallTreeHome.withValue(scratch.home) {
                    try InstallCommand.recordNoEncryptChoice(estate: record, now: now)
                }
            }
            guard case .unreadableEstateManifest(let url, _)? = error else {
                Issue.record("expected unreadableEstateManifest, got \(String(describing: error))")
                return
            }
            #expect(url == record.manifestURL)
        }
    }
}
#endif
