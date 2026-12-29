// HarnessPairTests.swift
//
// The harness pair: loadOrCreateInstallKey and writeInstallKey.
//
// Fenced behind MOOTX01_HARNESS_KEYFILE, as the key-custody API is. Run with the trait:
//
//   make test-one DIR=packages/libs/EstateEncryption \
//     SWIFT_TEST_ARGS="--traits HarnessKeyfile --filter [./]HarnessPairTests/"
//
// Test writes stay under fresh CustodyScratch UUID roots in $TMPDIR (R-317).

#if MOOTX01_HARNESS_KEYFILE

import Foundation
import Testing
@testable import EstateEncryption
import EstateEncryptionTestSupport

private typealias Migrator = EstateEncryptionMigrator
private typealias MigrationError = EstateEncryptionMigrator.MigrationError

@Suite("Harness pair: loadOrCreateInstallKey / writeInstallKey")
struct HarnessPairTests {

    @Test("loadOrCreate on an unreadable file: installKeyUnavailable, file unchanged",
          .enabled(if: notRoot, rootReason))
    func loadOrCreateUnreadable() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let bytes = randomKey()
        try bytes.write(to: s.keyURL)
        #expect(chmod(s.keyURL.path, 0o000) == 0)

        let error = #expect(throws: MigrationError.self) {
            try Migrator.loadOrCreateInstallKey(inDirectory: s.keyDir)
        }
        guard case .installKeyUnavailable = error else {
            Issue.record("expected installKeyUnavailable, got \(String(describing: error))")
            return
        }
        #expect(mode(s.keyURL) == 0o000)
        #expect(chmod(s.keyURL.path, 0o600) == 0)
        #expect(try Data(contentsOf: s.keyURL) == bytes)
    }

    @Test("loadOrCreate on a wrong-length file: installKeyMalformed, file unchanged")
    func loadOrCreateMalformed() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        try Data("seven b".utf8).write(to: s.keyURL)

        #expect(throws: MigrationError.installKeyMalformed(path: s.keyURL.path, count: 7)) {
            try Migrator.loadOrCreateInstallKey(inDirectory: s.keyDir)
        }
        #expect(try Data(contentsOf: s.keyURL) == Data("seven b".utf8))
    }

    @Test("loadOrCreate on a link or directory: installKeyPathOccupied, left intact",
          arguments: KeyPathOccupant.allCases)
    func loadOrCreateOccupied(_ occupant: KeyPathOccupant) throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let target = try occupant.plant(in: s)

        #expect(throws: MigrationError.installKeyPathOccupied(
            path: s.keyURL.path, kind: occupant.expectedKind)) {
            try Migrator.loadOrCreateInstallKey(inDirectory: s.keyDir)
        }
        try occupant.assertIntact(in: s, target: target)
    }

    @Test("loadOrCreate on an absent path: creates 0600, then returns the same key")
    func loadOrCreateCreates() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }

        let key = try Migrator.loadOrCreateInstallKey(inDirectory: s.keyDir)

        #expect(key.count == 32)
        #expect(mode(s.keyURL) == 0o600)
        #expect(try Migrator.loadOrCreateInstallKey(inDirectory: s.keyDir) == key)
    }

    @Test("writeInstallKey over an existing file: installKeyExists, old bytes intact")
    func writeOverExisting() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let old = randomKey()
        try old.write(to: s.keyURL)

        #expect(throws: MigrationError.installKeyExists(path: s.keyURL.path)) {
            try Migrator.writeInstallKey(randomKey(), inDirectory: s.keyDir)
        }
        #expect(try Data(contentsOf: s.keyURL) == old)
    }

    @Test("writeInstallKey over a link or directory: installKeyPathOccupied, left intact",
          arguments: KeyPathOccupant.allCases)
    func writeOverOccupied(_ occupant: KeyPathOccupant) throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let target = try occupant.plant(in: s)

        #expect(throws: MigrationError.installKeyPathOccupied(
            path: s.keyURL.path, kind: occupant.expectedKind)) {
            try Migrator.writeInstallKey(randomKey(), inDirectory: s.keyDir)
        }
        try occupant.assertIntact(in: s, target: target)
    }

    @Test("writeInstallKey on an absent path: written 0600")
    func writeAbsent() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let key = randomKey()

        try Migrator.writeInstallKey(key, inDirectory: s.keyDir)

        #expect(try Data(contentsOf: s.keyURL) == key)
        #expect(mode(s.keyURL) == 0o600)
    }
}

#endif
