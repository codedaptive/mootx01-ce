#if os(macOS)
import Foundation
import Testing
@_spi(Testing) import GeniusLocusKit
@testable import mootx01

extension DrainClosesEstateTests.UpgradeRefreshManifestKeyOrderTests {
    @Test func aRemovalThatLeavesTheDeclarationFailsClosed() throws {
        let scratch = try RefreshManifestScratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch)
        try writeDeclaration(for: scratch.record, encryption: .plaintext, format: .v1_18)
        let before = try refreshManifestBytes(of: scratch.record)
        let store = RefreshManifestKeyStore()
        let remover = RefreshManifestRemover(.returnsWithoutDeleting)

        let outcome = UpgradeCommand.refreshManifest(
            estate: scratch.record, admission: Self.admission,
            now: Self.now, provideKey: store.provide, clearDeclaration: { try remover.remove($0); return true })

        #expect(outcomeLabel(outcome) == "declarationRepairFailed(the plaintext declaration is still present after its removal)")
        #expect(remover.callCount == 1)
        #expect(store.provisionCount == 0, "a declaration that survived its removal must request no key")
        #expect(try refreshManifestBytes(of: scratch.record) == before,
                "a declaration that survived its removal must leave estate.json unchanged")
        #expect(!FileManager.default.fileExists(atPath: scratch.record.databaseURL.path))
        #expect(!FileManager.default.fileExists(atPath: scratch.record.directory.appendingPathComponent("db.key").path))
    }

    @Test func aDanglingLinkLeftAtTheManifestPathFailsClosed() throws {
        let scratch = try RefreshManifestScratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch)
        try writeDeclaration(for: scratch.record, encryption: .plaintext, format: .v1_18)
        let store = RefreshManifestKeyStore()
        let remover = RefreshManifestRemover(.leavesADanglingLink)

        let outcome = UpgradeCommand.refreshManifest(
            estate: scratch.record, admission: Self.admission,
            now: Self.now, provideKey: store.provide, clearDeclaration: { try remover.remove($0); return true })

        #expect(outcomeLabel(outcome) == "declarationRepairFailed(the plaintext declaration is still present after its removal)")
        #expect(remover.callCount == 1)
        #expect(store.provisionCount == 0, "a link left at the manifest path must request no key")
        #expect(try FileManager.default.destinationOfSymbolicLink(atPath: scratch.record.manifestURL.path)
                    == refreshManifestDanglingTarget(of: scratch.record).path,
                "nothing is written over the link left at the manifest path")
        #expect(!FileManager.default.fileExists(atPath: refreshManifestDanglingTarget(of: scratch.record).path),
                "nothing is written through the link")
        #expect(!FileManager.default.fileExists(atPath: scratch.record.databaseURL.path))
        #expect(!FileManager.default.fileExists(atPath: scratch.record.directory.appendingPathComponent("db.key").path))
    }

    @Test func anUnconfirmableRemovalFailsClosed() throws {
        let scratch = try RefreshManifestScratch()
        defer { scratch.tearDown() }
        defer { restoreSearchable(scratch.record) }
        try #require(scratch.catalogIsScratch)
        try writeDeclaration(for: scratch.record, encryption: .plaintext, format: .v1_18)
        let before = try refreshManifestBytes(of: scratch.record)
        let store = RefreshManifestKeyStore()
        let remover = RefreshManifestRemover(.leavesTheDirectoryUnsearchable)

        let outcome = UpgradeCommand.refreshManifest(
            estate: scratch.record, admission: Self.admission,
            now: Self.now, provideKey: store.provide, clearDeclaration: { try remover.remove($0); return true })
        restoreSearchable(scratch.record)

        let expected = getuid() == 0
            ? "the plaintext declaration is still present after its removal"
            : "the plaintext declaration's removal could not be confirmed: Permission denied (os error 13)"
        #expect(outcomeLabel(outcome) == "declarationRepairFailed(\(expected))")
        #expect(remover.callCount == 1)
        #expect(store.provisionCount == 0, "a removal that cannot be confirmed must request no key")
        #expect(try refreshManifestBytes(of: scratch.record) == before,
                "nothing is written after a removal that cannot be confirmed")
        #expect(!FileManager.default.fileExists(atPath: scratch.record.databaseURL.path))
        #expect(!FileManager.default.fileExists(atPath: scratch.record.directory.appendingPathComponent("db.key").path))
    }
}
#endif
