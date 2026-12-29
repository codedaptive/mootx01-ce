#if os(macOS)
import Foundation
import Testing
@_spi(Testing) import GeniusLocusKit
@testable import mootx01

extension DrainClosesEstateTests {
@Suite("install stale declaration key order", .serialized)
struct InstallStaleDeclarationKeyOrderTests {
    @Test("a stale plaintext declaration failure exits 1, not a usage error", arguments: [
        InstallCommand.StalePlaintextDeclarationError.provisionFailed("key provision refused"),
        .manifestWriteFailedKeyKept("manifest write refused"),
        .manifestWriteFailedWithoutKey("manifest write refused"),
    ])
    func aStalePlaintextDeclarationFailureExitsOne(_ failure: InstallCommand.StalePlaintextDeclarationError) {
        #expect(Mootx01.exitCode(for: failure).rawValue == 1)
    }

    @Test(arguments: [false, true])
    func aGuardedProviderProvidesTheKeyOnce(zeroLengthManifest: Bool) throws {
        let scratch = try Scratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch)
        if zeroLengthManifest { try Data().write(to: scratch.record.manifestURL) }
        let store = StaleDeclarationKeyStore()

        try InstallCommand.clearStalePlaintextDeclaration(
            estate: scratch.record, now: Self.now, provideKey: { record in
                if zeroLengthManifest {
                    #expect(try refreshManifestBytes(of: record) == Data())
                } else {
                    #expect(try refreshManifestBytes(of: record) == nil)
                }
                return try store.provideUnlessPlaintextDeclared(record)
            })

        #expect(store.provisionCalls.map(\.encryption) == [nil],
                "the key must be provided once, while nothing is declared")
        #expect(try EstateCatalog.readManifest(of: scratch.record).encryption == .encrypted)
    }

    @Test("an empty estate file under a plaintext declaration is refused its key and keeps the declaration")
    func anEmptyEstateFileDeclaredPlaintextIsRefusedItsKey() throws {
        let scratch = try Scratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch)
        try Data().write(to: scratch.record.databaseURL)
        let store = StaleDeclarationKeyStore()

        let failure = #expect(throws: InstallCommand.StalePlaintextDeclarationError.self) {
            try InstallCommand.clearStalePlaintextDeclaration(
                estate: scratch.record, now: Self.now, provideKey: store.provideUnlessPlaintextDeclared)
        }

        guard case .provisionFailed? = failure else {
            Issue.record("expected provisionFailed, got \(String(describing: failure))")
            return
        }
        #expect(store.mintCount == 0)
        #expect(try EstateCatalog.readManifest(of: scratch.record).encryption == .plaintext)
    }

    @Test(arguments: [false, true])
    func aFailedDeclarationRemovalProvidesNoKey(ciphertext: Bool) throws {
        let scratch = try Scratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch)
        let before = try Data(contentsOf: scratch.record.manifestURL)
        let store = StaleDeclarationKeyStore()
        var refreshCalls = 0

        if ciphertext {
            try Data(repeating: 0xA7, count: 4096).write(to: scratch.record.databaseURL)
            #expect(throws: EstateOpenPosture.PostureMismatch.plaintextDeclaredOnNonPlaintextFile) {
                try InstallCommand.clearStalePlaintextDeclaration(
                    estate: scratch.record, now: Self.now, provideKey: store.provide,
                    refreshManifest: { _, _ in refreshCalls += 1 })
            }
        } else {
            #expect(throws: InstallCommand.StalePlaintextDeclarationError.manifestWriteFailedWithoutKey("manifest removal refused")) {
                try InstallCommand.clearStalePlaintextDeclaration(
                    estate: scratch.record, now: Self.now, provideKey: store.provide,
                    clearDeclaration: { _ in throw StaleDeclarationStubFailure.removal },
                    refreshManifest: { _, _ in refreshCalls += 1 })
            }
        }

        #expect(store.provisionCalls.isEmpty)
        #expect(refreshCalls == 0)
        #expect(try Data(contentsOf: scratch.record.manifestURL) == before)
    }

    @Test("a failed key provision refuses the encrypted manifest write and leaves no manifest")
    func aFailedKeyProvisionRefusesTheEncryptedManifestWrite() throws {
        let scratch = try Scratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch)
        var providerCalls = 0
        var refreshCalls = 0

        do {
            try InstallCommand.clearStalePlaintextDeclaration(
                estate: scratch.record, now: Self.now,
                provideKey: { record in
                    providerCalls += 1
                    #expect(!FileManager.default.fileExists(atPath: record.manifestURL.path))
                    throw StaleDeclarationStubFailure.provision
                },
                refreshManifest: { _, _ in refreshCalls += 1 })
            Issue.record("a failed key provision must refuse the manifest write")
        } catch let failure as InstallCommand.StalePlaintextDeclarationError {
            #expect(failure == .provisionFailed("key provision refused"))
            #expect(failure.description.contains("Pass --no-encrypt if plaintext was intended."))
        }

        #expect(providerCalls == 1)
        #expect(refreshCalls == 0)
        #expect(!FileManager.default.fileExists(atPath: scratch.record.manifestURL.path))
    }

    @Test("a transient estate records the off posture without providing a key")
    func aTransientEstateDoesNotProvideAKey() throws {
        let scratch = try Scratch(kind: .transient)
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch)
        let store = StaleDeclarationKeyStore()

        try InstallCommand.clearStalePlaintextDeclaration(
            estate: scratch.record, now: Self.now, provideKey: store.provide)

        #expect(store.provisionCalls.isEmpty)
        #expect(store.mintCount == 0)
        #expect(try EstateCatalog.readManifest(of: scratch.record).encryption == .off)
    }
}
}
#endif
