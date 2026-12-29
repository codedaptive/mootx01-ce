import Foundation
import Testing
import AriaMCP
@_spi(Testing) import GeniusLocusKit
@testable import MootDaemonProvider

// Estate convergence adversarial matrix: escrow rules (never mint over ciphertext).
//
// Every clock and byte of randomness is injected. No test touches
// any real estate, provider directory, or Keychain: filesystem work happens
// in per-test scratch directories, Keychain work in recording fakes.
// Shared fixtures: EstateConvergenceSupport.swift.

// MARK: - 6. Escrow rules

@Suite("Key escrow rules — never mint over ciphertext")
struct EscrowRulesTests {

    @Test("encrypted source + escrowed key → use escrow, verify read-only before copy")
    func encryptedWithKey() {
        #expect(EscrowRules.judge(encryption: .encrypted, escrowRead: .found([UInt8](repeating: 1, count: 32)))
                == .useEscrowedKeyAfterReadOnlyVerify)
    }

    @Test("encrypted source + absent key → refuse; minting over ciphertext is forbidden")
    func encryptedWithoutKey() {
        #expect(EscrowRules.judge(encryption: .encrypted, escrowRead: .notFound)
                == .refuse(.keyAbsentForCiphertext))
    }

    @Test("encrypted source + fatal Keychain classification → refuse fatally, never absence")
    func encryptedFatal() {
        #expect(EscrowRules.judge(encryption: .encrypted, escrowRead: .missingEntitlement)
                == .refuse(.keychainFatal))
        #expect(EscrowRules.judge(encryption: .encrypted, escrowRead: .interactionRequired)
                == .refuse(.keychainFatal))
        #expect(EscrowRules.judge(encryption: .encrypted, escrowRead: .unavailable)
                == .refuse(.keychainFatal))
    }

    @Test("an off estate moves with no key and no escrow read")
    func offMovesWithoutKey() {
        var reads = 0
        func read() -> KeychainReadResult { reads += 1; return .found([UInt8](repeating: 1, count: 32)) }
        #expect(EscrowRules.judge(encryption: .off, escrowRead: read()) == .moveWithoutKey)
        #expect(reads == 0)
    }

    @Test("off comes only from the manifest the catalog reads; file magic alone gives plaintext")
    func offOnlyFromCatalogManifest() throws {
        let scratch = try ConvergenceScratch()
        let record = EstateRecord(name: "default", directory: scratch.url.appendingPathComponent("default", isDirectory: true))
        try FileManager.default.createDirectory(
            at: record.directory, withIntermediateDirectories: false, attributes: [.posixPermissions: 0o700])
        try Data(Array("SQLite format 3".utf8) + [0] + [UInt8](repeating: 7, count: 16)).write(to: record.databaseURL)
        func observed() -> EncryptionPosture {
            DefaultEstateCensus.observeFileLevel(
                candidateClass: .canonical, mainURL: record.databaseURL,
                keyReachability: .notProbed, receiptCoverage: .none
            ).encryption
        }
        try EstateCatalog.$scopedConfigurationDirectory.withValue(
            scratch.url.appendingPathComponent("config", isDirectory: true)
        ) {
            #expect(observed() == .plaintext)
            try EstateCatalog.writeManifest(EstateManifest(
                name: "default", schemaVersion: GeniusLocusKitSchema.version, formatVersion: .current,
                encryption: .off, created: "2026-12-25T00:00:00Z"), to: record)
            #expect(observed() == .off)
        }
    }

    @Test("a file recorded off without the plaintext magic is refused, never judged off")
    func recordedOffCiphertextRefused() throws {
        let scratch = try ConvergenceScratch()
        let main = scratch.url.appendingPathComponent("estate.sqlite")
        try Data([UInt8](repeating: 0xA5, count: 32)).write(to: main)
        let posture = DefaultEstateCensus.encryptionPosture(ofMainAt: main, recorded: .off)
        #expect(posture == .contradictsManifest)
        #expect(EscrowRules.judge(encryption: posture, escrowRead: .found([UInt8](repeating: 1, count: 32)))
                == .refuse(.manifestContradictsFile))
    }

    @Test("a recorded-plaintext estate still needs the user-approved encryption upgrade first")
    func recordedPlaintextRequiresUpgrade() throws {
        let scratch = try ConvergenceScratch()
        let main = scratch.url.appendingPathComponent("estate.sqlite")
        try Data(Array("SQLite format 3".utf8) + [0] + [UInt8](repeating: 7, count: 16)).write(to: main)
        let posture = DefaultEstateCensus.encryptionPosture(ofMainAt: main, recorded: .plaintext)
        #expect(posture == .plaintext)
        #expect(EscrowRules.judge(encryption: posture, escrowRead: .notFound)
                == .refuse(.plaintextRequiresEncryptionUpgrade))
    }

    @Test("an unreadable source refuses")
    func unreadableRefuses() {
        #expect(EscrowRules.judge(encryption: .unreadable, escrowRead: .notFound)
                == .refuse(.sourceUnreadable))
    }
}
