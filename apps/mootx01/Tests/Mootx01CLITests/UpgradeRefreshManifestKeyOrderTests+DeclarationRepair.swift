#if os(macOS)
import Foundation
import Testing
@_spi(Testing) import GeniusLocusKit
@testable import mootx01

extension DrainClosesEstateTests.UpgradeRefreshManifestKeyOrderTests {
    enum RepairCase: CaseIterable, Sendable { case absent, plaintext, zeroLengthManifest, ciphertext }

    @Test(arguments: RepairCase.allCases)
    func declarationRepair(_ row: RepairCase) throws {
        let scratch = try RefreshManifestScratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch)
        let record = scratch.record
        try writeDeclaration(for: record, encryption: .plaintext, format: .v1_18)
        switch row {
        case .absent: break
        case .plaintext: try Data("SQLite format 3\0".utf8).write(to: record.databaseURL)
        case .zeroLengthManifest: try Data().write(to: record.manifestURL)
        case .ciphertext: try Data(repeating: 0xA7, count: 4096).write(to: record.databaseURL)
        }
        let before = try refreshManifestBytes(of: record)
        let store = RefreshManifestKeyStore()
        let outcome = UpgradeCommand.refreshManifest(
            estate: record, admission: Self.admission, now: Self.now,
            provideKey: { estate in
                switch row {
                case .absent: #expect(try refreshManifestBytes(of: estate) == nil)
                case .zeroLengthManifest: #expect(try refreshManifestBytes(of: estate) == Data())
                default: Issue.record("unexpected key request")
                }
                return try store.provide(estate)
            })

        switch row {
        case .absent, .zeroLengthManifest:
            #expect(store.manifestsAtProvision == [nil])
            #expect(outcomeLabel(outcome) == "refreshed")
            let manifest = try EstateCatalog.readManifest(of: record)
            #expect(manifest.encryption == .encrypted)
            #expect(manifest.formatVersion == .v1_19)
            #expect(!FileManager.default.fileExists(atPath: record.databaseURL.path))
        case .plaintext:
            #expect(store.provisionCount == 0)
            #expect(outcomeLabel(outcome) == "unchanged")
            #expect(try refreshManifestBytes(of: record) == nil)
        case .ciphertext:
            guard case .declarationRemovalFailed(let error) = outcome else {
                Issue.record("expected posture refusal, got \(outcomeLabel(outcome))")
                return
            }
            #expect(error as? EstateOpenPosture.PostureMismatch == .plaintextDeclaredOnNonPlaintextFile)
            #expect(store.provisionCount == 0)
            #expect(try refreshManifestBytes(of: record) == before)
        }
    }

    @Test func aFailedDeclarationRemovalFailsClosed() throws {
        let scratch = try RefreshManifestScratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch)
        try writeDeclaration(for: scratch.record, encryption: .plaintext, format: .v1_18)
        let before = try refreshManifestBytes(of: scratch.record)
        let store = RefreshManifestKeyStore()
        let remover = RefreshManifestRemover(.fails)

        let outcome = UpgradeCommand.refreshManifest(
            estate: scratch.record, admission: Self.admission,
            now: Self.now, provideKey: store.provide, clearDeclaration: { try remover.remove($0); return true })

        #expect(outcomeLabel(outcome) == "declarationRemovalFailed(manifest removal refused)")
        if case .declarationRemovalFailed(let error) = outcome {
            #expect(error as? RefreshManifestStubFailure == .removalRefused)
        }
        #expect(remover.callCount == 1)
        #expect(store.provisionCount == 0, "a failed removal must request no key")
        #expect(try refreshManifestBytes(of: scratch.record) == before,
                "a failed removal must leave estate.json unchanged")
        #expect(!FileManager.default.fileExists(atPath: scratch.record.databaseURL.path))
        #expect(!FileManager.default.fileExists(atPath: scratch.record.directory.appendingPathComponent("db.key").path))
    }

    @Test func aRemovalBoundToAnotherDirectoryFailsWithRecordMismatch() throws {
        let scratch = try RefreshManifestScratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch)
        let registered = scratch.record
        let otherDirectory = scratch.root.appendingPathComponent("other-estate", isDirectory: true)
        try FileManager.default.createDirectory(at: otherDirectory, withIntermediateDirectories: true)
        let inspected = EstateRecord(name: registered.name, directory: otherDirectory, backend: .sqlite)
        let catalogRecord = try #require(EstateCatalog.load().records.first {
            $0.name == registered.name && $0.kind == .registered
        })
        try writeDeclaration(for: registered, encryption: .plaintext, format: .v1_18)
        try writeDeclaration(for: inspected, encryption: .plaintext, format: .v1_18)
        let registeredBytes = try Data(contentsOf: registered.manifestURL)
        let inspectedBytes = try Data(contentsOf: inspected.manifestURL)
        let store = RefreshManifestKeyStore()

        let outcome = UpgradeCommand.refreshManifest(
            estate: inspected, admission: Self.admission,
            now: Self.now, provideKey: store.provide)

        if case .declarationRemovalFailed(let error) = outcome {
            #expect(error as? EstateCatalogError == .recordMismatch(
                name: registered.name, expectedDirectory: inspected.directory, actualDirectory: catalogRecord.directory))
            #expect(String(describing: error) == "estate '\(registered.name)' does not match the inspected record (expected directory: \(inspected.directory.path), registered directory: \(registered.directory.path)); the manifest is kept")
        } else {
            Issue.record("expected declarationRemovalFailed, got \(outcomeLabel(outcome))")
        }
        #expect(store.provisionCount == 0)
        #expect(try refreshManifestBytes(of: registered) == registeredBytes)
        #expect(try refreshManifestBytes(of: inspected) == inspectedBytes)
        #expect(!FileManager.default.fileExists(atPath: registered.directory.appendingPathComponent("db.key").path))
        #expect(!FileManager.default.fileExists(atPath: inspected.directory.appendingPathComponent("db.key").path))
    }
}
#endif
