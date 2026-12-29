import EstateEncryption
import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import MootCommunityDaemon
import Testing

@Suite("Community posture before relocation")
struct CommunityPostureCheckBeforeRelocationTests {
    enum LegacyState: CaseIterable, Sendable {
        case plaintext
        case plaintextWithMalformedManifest
        #if MOOTX01_HARNESS_KEYFILE
        case absentWithKey
        #endif
        case absent
    }

    @Test(arguments: LegacyState.allCases)
    func checkRunsBeforeRelocation(state: LegacyState) async throws {
        let scratch = try MigrationScratch(kind: .registered)
        defer { scratch.remove() }
        let readiness = LegacyAppEstateReadiness(configurationDirectory: scratch.configurationDirectory)
        let host = makeHost(scratch: scratch, readiness: readiness)
        let legacy: Data?
        let expected: EstateOpenPosture.PostureMismatch?
        switch state {
        case .plaintext, .plaintextWithMalformedManifest:
            try FileManager.default.createDirectory(at: scratch.legacyDirectory, withIntermediateDirectories: true)
            legacy = Data("SQLite format 3\0legacy estate".utf8)
            try legacy?.write(to: scratch.legacyDatabase)
            if state == .plaintextWithMalformedManifest {
                try FileManager.default.createDirectory(at: scratch.record.directory, withIntermediateDirectories: true)
                try Data("not JSON".utf8).write(to: scratch.record.manifestURL)
            }
            expected = .encryptedRequestedOnPlaintextFile
        #if MOOTX01_HARNESS_KEYFILE
        case .absentWithKey:
            try FileManager.default.createDirectory(at: scratch.legacyDirectory, withIntermediateDirectories: true)
            _ = try EstateEncryptionMigrator.loadOrCreateInstallKey(inDirectory: scratch.legacyDirectory)
            legacy = nil
            expected = .keyHeldForAbsentLegacyDatabase
        #endif
        case .absent:
            legacy = nil
            expected = nil
        }

        if state == .plaintextWithMalformedManifest {
            await #expect(throws: EstateCatalogError.self) { try await host.openEstate() }
        } else if let expected {
            await #expect(throws: expected) { try await host.openEstate() }
        } else {
            await #expect(throws: LegacyAppEstateReadiness.Error.appPreparationNotConfirmed(marker: readiness.markerURL)) {
                try await host.openEstate()
            }
        }
        #expect(FileManager.default.contents(atPath: scratch.legacyDatabase.path) == legacy)
        if state == .plaintextWithMalformedManifest {
            #expect(!FileManager.default.fileExists(atPath: scratch.record.databaseURL.path))
        } else {
            #expect(!FileManager.default.fileExists(atPath: scratch.record.directory.path))
        }
    }
}
