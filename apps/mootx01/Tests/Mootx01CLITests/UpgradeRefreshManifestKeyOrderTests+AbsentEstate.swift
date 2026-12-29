#if os(macOS)
import Foundation
import Testing
@_spi(Testing) import GeniusLocusKit
@testable import mootx01

extension DrainClosesEstateTests.UpgradeRefreshManifestKeyOrderTests {
    @Test func upgradeAbsentProvidesKeyBeforeManifest() throws {
        let scratch = try RefreshManifestScratch()
        defer { scratch.tearDown() }
        let store = RefreshManifestKeyStore()
        let outcome = UpgradeCommand.refreshManifest(estate: scratch.record, admission: Self.admission,
            now: Self.now, provideKey: store.provide, clearDeclaration: expectNoClear)
        #expect(outcomeLabel(outcome) == "refreshed")
        #expect(store.provisionCount == 1)
        #expect(store.manifestsAtProvision == [nil])
        #expect(try EstateCatalog.readManifest(of: scratch.record).encryption == .encrypted)
    }

    @Test(arguments: [false, true])
    func upgradeAbsentRefusalLeavesManifestUntouched(existingManifest: Bool) throws {
        let scratch = try RefreshManifestScratch()
        defer { scratch.tearDown() }
        if existingManifest {
            try EstateCatalog.writeManifest(EstateManifest(name: scratch.record.name,
                schemaVersion: GeniusLocusKitSchema.version, formatVersion: .current,
                encryption: .encrypted, created: "2026-10-26T00:00:00Z"), to: scratch.record)
        }
        let before = try refreshManifestBytes(of: scratch.record)
        let store = RefreshManifestKeyStore(refuses: true)
        let outcome = UpgradeCommand.refreshManifest(estate: scratch.record, admission: Self.admission,
            now: Self.now, provideKey: store.provide, clearDeclaration: expectNoClear)
        guard case .keyProvisionFailed(let cause) = outcome else {
            Issue.record("expected retained key provision error, got \(outcomeLabel(outcome))"); return
        }
        #expect(cause as? RefreshManifestStubFailure == .provisionRefused)
        #expect(store.provisionCount == 1)
        #expect(try refreshManifestBytes(of: scratch.record) == before)
        #expect(!FileManager.default.fileExists(atPath: scratch.record.databaseURL.path))
    }

    @Test func upgradeAbsentTransientProvidesNoKey() throws {
        let scratch = try RefreshManifestScratch(kind: .transient)
        defer { scratch.tearDown() }
        let store = RefreshManifestKeyStore()
        _ = UpgradeCommand.refreshManifest(estate: scratch.record, admission: Self.admission,
            now: Self.now, provideKey: store.provide, clearDeclaration: expectNoClear)
        #expect(store.provisionCount == 0)
    }

    @Test(arguments: [EstateOpenPosture.FileState.empty, .ciphertext, .plaintext, .absent], [false, true])
    func nonFileManifestPostureSkipsKeyProvider(state: EstateOpenPosture.FileState, declaresPlaintext: Bool) throws {
        let scratch = try RefreshManifestScratch()
        defer { scratch.tearDown() }
        let record = EstateRecord(name: scratch.record.name, directory: scratch.record.directory,
                                  backend: .postgresql(connectionString: "not-postgres://unused/estate"))
        if declaresPlaintext {
            try EstateCatalog.writeManifest(EstateManifest(name: record.name,
                schemaVersion: GeniusLocusKitSchema.version, formatVersion: .current,
                encryption: .plaintext, created: "2026-10-26T00:00:00Z"), to: record)
        }
        let expected: EstateManifest.Encryption
        switch state {
        case .empty:
            try Data().write(to: record.databaseURL)
            expected = declaresPlaintext ? .plaintext : .encrypted
        case .ciphertext:
            try Data("ciphertext bytes, not a SQLite header".utf8).write(to: record.databaseURL)
            expected = .encrypted
        case .plaintext:
            try Data("SQLite format 3\0".utf8).write(to: record.databaseURL)
            expected = .plaintext
        case .absent:
            expected = .plaintext
        }
        #expect(EstateOpenPosture.fileState(at: record.databaseURL) == state)
        let store = RefreshManifestKeyStore(refuses: true)
        let outcome = UpgradeCommand.refreshManifest(estate: record, admission: Self.admission,
            now: Self.now, provideKey: store.provide, clearDeclaration: expectNoClear)
        #expect(outcomeLabel(outcome) == (declaresPlaintext && state != .ciphertext ? "unchanged" : "refreshed"))
        #expect(store.provisionCount == 0)
        #expect(try EstateCatalog.readManifest(of: record).encryption == expected)
    }

    @Test(arguments: [false, true])
    func upgradeAbsentInsideInstallTreeRefuses(emptyFile: Bool) throws {
        let treeHome = try InstallTreeScratchHome()
        defer { treeHome.tearDown() }
        let directory = URL(fileURLWithPath: treeHome.tree + "/estates/work", isDirectory: true)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        let record = EstateRecord(name: "work", directory: directory)
        try writeDeclaration(for: record, encryption: .plaintext, format: .v1_18)
        if emptyFile { try Data().write(to: record.databaseURL) }
        let before = try refreshManifestBytes(of: record)
        let store = RefreshManifestKeyStore()
        let outcome = EstateCatalog.$scopedInstallTreeHome.withValue(treeHome.home) {
            UpgradeCommand.refreshManifest(estate: record, admission: Self.admission,
            now: Self.now, provideKey: store.provide, clearDeclaration: expectNoClear)
        }
        #expect(outcomeLabel(outcome) == "insideInstallTree(refused: \(record.directory.path) is inside \(treeHome.tree), which uninstall removes; choose a path outside it)")
        #expect(store.provisionCount == 0)
        #expect(try refreshManifestBytes(of: record) == before)
        #expect(!FileManager.default.fileExists(atPath: directory.appendingPathComponent("db.key").path))
    }
}
#endif
