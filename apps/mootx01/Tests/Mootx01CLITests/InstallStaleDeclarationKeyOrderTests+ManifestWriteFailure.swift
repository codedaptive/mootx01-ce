// InstallStaleDeclarationKeyOrderTests+ManifestWriteFailure.swift
//
// The install stale declaration key order suite's manifest-write failures:
// with a provider the key is kept and a retry mints none; with no provider
// the failure claims no key.

#if os(macOS)
import Foundation
import Testing
@_spi(Testing) import GeniusLocusKit
@testable import mootx01

extension DrainClosesEstateTests.InstallStaleDeclarationKeyOrderTests {
    /// Proves key-before-manifest ordering and no disposal with a stub store,
    /// not Keychain persistence: a retry loads the first call's key and mints none.
    @Test("a failed manifest write keeps the key and the retry mints none")
    func aFailedManifestWriteKeepsTheKeyAndTheRetryMintsNone() throws {
        let scratch = try Scratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch)
        let store = StaleDeclarationKeyStore()
        let key = Data(repeating: 0x2A, count: 32)

        do {
            try InstallCommand.clearStalePlaintextDeclaration(
                estate: scratch.record, now: Self.now, provideKey: store.provide,
                refreshManifest: { _, now in
                    #expect(now == Self.now)
                    throw StaleDeclarationStubFailure.manifest
                })
            Issue.record("the failed manifest write must fail install")
        } catch let failure as InstallCommand.StalePlaintextDeclarationError {
            #expect(failure == .manifestWriteFailedKeyKept("manifest write refused"))
            #expect(failure.description.contains(
                "The encrypted manifest was not written; the estate's key was kept, and running `mootx01 install` again does not make another."))
            #expect(!failure.description.contains("Pass --no-encrypt"))
        }

        #expect(store.provisionCalls.count == 1)
        #expect(store.storedKey(for: scratch.record) == key)
        #expect(store.mintCount == 1)
        #expect(!FileManager.default.fileExists(atPath: scratch.record.manifestURL.path))

        try InstallCommand.clearStalePlaintextDeclaration(
            estate: scratch.record, now: Self.now, provideKey: store.provide)

        #expect(store.provisionCalls.map(\.origin) == [.minted, .existing])
        #expect(store.provisionCalls.map(\.key) == [key, key])
        #expect(store.provisionCalls.map(\.encryption) == [nil, nil])
        #expect(store.storedKey(for: scratch.record) == key)
        #expect(store.mintCount == 1, "retry must reuse the retained key, not mint another")
        #expect(try EstateCatalog.readManifest(of: scratch.record).encryption == .encrypted)
    }

    @Test("a manifest failure with no provider does not claim a key was kept")
    func aFailedManifestWriteWithoutAProviderReportsNoKey() throws {
        let scratch = try Scratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch)
        let before = try Data(contentsOf: scratch.record.manifestURL)

        do {
            try InstallCommand.clearStalePlaintextDeclaration(
                estate: scratch.record, now: Self.now, provideKey: nil,
                refreshManifest: { _, _ in throw StaleDeclarationStubFailure.manifest })
            Issue.record("the failed manifest write must fail install without claiming a retained key")
        } catch let failure as InstallCommand.StalePlaintextDeclarationError {
            #expect(failure == .manifestWriteFailedWithoutKey("manifest write refused"))
            #expect(failure.description.contains(
                "The estate was not switched to encrypted; no key was provided, and running `mootx01 install` again retries."))
            #expect(!failure.description.contains("key was kept"))
            #expect(!failure.description.contains("Pass --no-encrypt"))
        }

        #expect(try Data(contentsOf: scratch.record.manifestURL) == before)
    }
}
#endif
