// NewEstatePostureResolutionTests.swift
//
// Resolving the posture (rule P).

#if canImport(Security)
import Testing
import Foundation
import Synchronization
@testable import MootManager
@testable import MootManagerTestSupport
@_spi(Testing) import GeniusLocusKit
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitSQLiteTestSupport

// MARK: - Resolving the posture (rule P)

@Suite("NewEstatePosture: resolving the posture (rule P)")
struct NewEstatePostureResolutionTests {

    @Test("P: the default source resolves from the default record's manifest",
          arguments: [(EstateManifest.Encryption.plaintext, NewEstatePosture.plaintext),
                      (.encrypted, .encrypted), (.off, .off)])
    func defaultSourceResolvesFromDefaultRecordManifest(
        encryption: EstateManifest.Encryption, expected: NewEstatePosture
    ) async throws {
        try await withPostureFixture { fx in
            try await EstateCatalog.$scopedConfigurationDirectory.withValue(fx.scratch) {
                try writeDefaultCatalog(encryption: encryption)
                #expect(NewEstatePostureSource.defaultEstate.resolve() == expected)
            }
        }
    }

    /// Rule P, fail secure. No catalog and a catalog with no estate.json each
    /// resolve to encrypted.
    @Test("P: an unreadable posture resolves to encrypted")
    func unreadablePostureResolvesEncrypted() async throws {
        try await withPostureFixture { fx in
            try await EstateCatalog.$scopedConfigurationDirectory.withValue(fx.scratch) {
                #expect(NewEstatePostureSource.defaultEstate.resolve() == .encrypted,
                        "no catalog must resolve to encrypted")
                _ = try EstateCatalog.create()
                #expect(NewEstatePostureSource.defaultEstate.resolve() == .encrypted,
                        "a catalog without a manifest must resolve to encrypted")
                // GeniusLocusKit's EstateCatalog tests pin the unknown-key refusal.
            }
        }
    }

    /// Rule P. The encrypted source reads nothing, so a plaintext manifest does not
    /// change its answer.
    @Test("P: the encrypted source resolves to encrypted whatever the manifest says")
    func encryptedSourceIgnoresManifest() async throws {
        try await withPostureFixture { fx in
            try await EstateCatalog.$scopedConfigurationDirectory.withValue(fx.scratch) {
                try writeDefaultCatalog(encryption: .plaintext)
                #expect(NewEstatePostureSource.encrypted.resolve() == .encrypted)
            }
        }
    }
}
#endif
