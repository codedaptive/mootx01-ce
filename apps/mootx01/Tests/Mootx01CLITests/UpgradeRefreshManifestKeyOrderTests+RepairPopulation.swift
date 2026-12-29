#if os(macOS)
import Foundation
import Testing
@_spi(Testing) import GeniusLocusKit
@testable import mootx01

extension DrainClosesEstateTests.UpgradeRefreshManifestKeyOrderTests {
    @Test func anEmptyDatabaseKeepsTheDeclaration() throws {
        let scratch = try RefreshManifestScratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch)
        try writeDeclaration(for: scratch.record, encryption: .plaintext, format: .v1_18)
        try Data().write(to: scratch.record.databaseURL)
        let store = RefreshManifestKeyStore()

        _ = UpgradeCommand.refreshManifest(
            estate: scratch.record, admission: Self.admission,
            now: Self.now, provideKey: store.provide, clearDeclaration: expectNoClear)

        #expect(try EstateCatalog.readManifest(of: scratch.record).encryption == .plaintext)
        #expect(store.provisionCount == 0)
    }

    @Test(arguments: OutsidePopulation.allCases)
    func theDeclarationRepairSkipsEstatesOutsideItsPopulation(shape: OutsidePopulation) throws {
        let scratch = try RefreshManifestScratch(kind: shape == .transient ? .transient : .registered)
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch)
        var record = scratch.record
        switch shape {
        case .postgresql:
            record = EstateRecord(name: scratch.record.name, directory: scratch.record.directory,
                                  backend: .postgresql(connectionString: "not-postgres://unused/estate"))
            try writeDeclaration(for: record, encryption: .plaintext, format: .v1_18)
        case .transient, .legacyMarker:
            try writeDeclaration(for: record, encryption: .plaintext, format: .v1_18)
        case .stamp119:
            try writeDeclaration(for: record, encryption: .plaintext, format: .v1_19)
        case .encryptedDeclaration:
            try writeDeclaration(for: record, encryption: .encrypted, format: .v1_18)
        case .absentManifest:
            break
        }
        if shape == .legacyMarker { try Data().write(to: record.legacyEncryptionOptOutURL) }
        try #require(EstateOpenPosture.fileState(at: record.databaseURL) == .absent)
        let store = RefreshManifestKeyStore()

        _ = UpgradeCommand.refreshManifest(
            estate: record, admission: Self.admission,
            now: Self.now, provideKey: store.provide, clearDeclaration: expectNoClear)

        switch shape {
        case .postgresql, .stamp119, .legacyMarker:
            #expect(try EstateCatalog.readManifest(of: record).encryption == .plaintext,
                    "the declaration is kept, not repaired")
            #expect(store.provisionCount == 0)
        case .transient:
            #expect(try EstateCatalog.readManifest(of: record).encryption == .off,
                    "GeniusLocusKit records off for a transient estate with a plaintext declaration")
            #expect(store.provisionCount == 0)
        case .encryptedDeclaration, .absentManifest:
            #expect(try EstateCatalog.readManifest(of: record).encryption == .encrypted)
        }
    }
}
#endif
