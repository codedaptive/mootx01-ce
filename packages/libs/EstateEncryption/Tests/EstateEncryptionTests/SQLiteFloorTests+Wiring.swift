// SQLiteFloorTests+Wiring.swift
//
// The SQLite floor and cipher check, wired into the three entry points (contract F7 to F9).
//
// The wiring. `checkLinkedEngine()` is the first statement of `migrate`, `exportEncryptedCopy`
// and `verifyEncryptedCopy`: it runs ahead of the encrypting-path directory guard and outside the
// verify catch. F7 and F8 drive all three under an override, with a directory planted at
// `<estate>.encrypting` and an existing copy. A check that sat below the guard would surface as
// `encryptingPathIsDirectory`; a check inside the verify catch would remove the existing copy.
// Both would change the outcome, so each refusal is checked for no change.
//
// Default lane, run through make:
//
//   make test-one DIR=packages/libs/EstateEncryption SWIFT_TEST_ARGS="--filter SQLiteFloorTests"
//
// Every test works in a fresh temporary directory and removes it on exit, pass or fail.

import Foundation
import SQLCipher
import EstateEncryption
import Testing
@testable import EstateEncryption
import EstateEncryptionTestSupport

private typealias Migrator = EstateEncryptionMigrator
private typealias MigrationError = EstateEncryptionMigrator.MigrationError

/// The estate name every vector uses.
private let estateName = "estate.sqlite"

/// A 32-byte key. The wiring refusals happen before the key is read, so any key of the required
/// length serves; it is the key the export would take.
private let testKey = Data(repeating: 0x42, count: 32)

/// The bytes of the existing copy that `verifyEncryptedCopy` is handed in F7 and F8. A refusal
/// must leave the copy in place with these bytes. A verify whose catch ran would remove it.
private let copyBytes = Data("an existing copy that a refused verify must not touch".utf8)

/// Drives `migrate`, `exportEncryptedCopy` and `verifyEncryptedCopy` under `engine` against one
/// plaintext estate and one existing copy, and checks that each refuses with `expected` and
/// changes nothing.
///
/// The estate is plaintext and the daemon is built as running. The directory planted at
/// `<estate>.encrypting` is a second refusal: past the engine check, `migrate` would hit the
/// directory guard and throw `encryptingPathIsDirectory`, a different error from `expected`. So
/// the expected error proves the check comes first. The running daemon recorder proves the
/// daemon is never queried.
private func assertWiringRefuses(
    _ engine: Migrator.LinkedEngine, expecting expected: MigrationError, in dir: URL
) throws {
    let estate = dir.appendingPathComponent(estateName)
    try makePlaintextEstate(at: estate)
    let staleCopy = dir.appendingPathComponent(estateName + ".encrypting")
    try plantDirectory(at: staleCopy)
    let existingCopy = dir.appendingPathComponent("copy.sqlite")
    try copyBytes.write(to: existingCopy)
    let destination = dir.appendingPathComponent("export.sqlite")
    let listingBefore = try FileManager.default.contentsOfDirectory(atPath: dir.path).sorted()
    let estateBefore = try Data(contentsOf: estate)
    let daemon = DaemonRecorder(running: true)

    #expect(throws: expected) {
        _ = try Migrator.$linkedEngineOverride.withValue(engine) {
            try Migrator.migrate(
                estateURL: estate, key: testKey, daemon: daemon.control, trash: Migrator.retainOriginal)
        }
    }
    #expect(throws: expected) {
        try Migrator.$linkedEngineOverride.withValue(engine) {
            try Migrator.exportEncryptedCopy(from: estate, to: destination, key: testKey)
        }
    }
    #expect(throws: expected) {
        _ = try Migrator.$linkedEngineOverride.withValue(engine) {
            try Migrator.verifyEncryptedCopy(
                original: estate, encryptedCopy: existingCopy, key: testKey)
        }
    }

    #expect(
        !entryExists(destination.path),
        "exportEncryptedCopy created its destination before it refused")
    #expect(try Data(contentsOf: estate) == estateBefore, "the estate's bytes changed")
    #expect(
        try Data(contentsOf: existingCopy) == copyBytes,
        "the existing copy was changed or removed by a refused verify")
    #expect(
        directoryIsIntact(staleCopy.path),
        "the directory at <estate>.encrypting was removed or changed")
    #expect(
        try FileManager.default.contentsOfDirectory(atPath: dir.path).sorted() == listingBefore,
        "the folder listing changed")
    #expect(
        daemon.recordedCalls.isEmpty,
        "the daemon was queried or stopped: \(daemon.recordedCalls)")
}

extension SQLiteFloorTests {

    /// F7. Version wiring. With the linked version one below the floor and a cipher named, all
    /// three entry points refuse with `sqliteVersionBelowFloor` before the directory guard, without
    /// querying the daemon, and without changing the estate, the destination or the existing copy.
    @Test("F7: a version below the floor refuses migrate, export and verify before any change")
    func f07VersionBelowFloorRefusesWiring() throws {
        let dir = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let sqliteFloor = Migrator.sqliteVersionFloor
        try assertWiringRefuses(
            Migrator.LinkedEngine(versionNumber: sqliteFloor - 1, cipherVersion: "x"),
            expecting: MigrationError.sqliteVersionBelowFloor(linked: sqliteFloor - 1, floor: sqliteFloor),
            in: dir)
    }

    /// F8. Cipher wiring. With the version at the floor and no cipher, all three entry points
    /// refuse with `cipherNotLinked`, under the same no-change conditions as F7.
    @Test("F8: a missing cipher refuses migrate, export and verify before any change")
    func f08CipherNotLinkedRefusesWiring() throws {
        let dir = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        try assertWiringRefuses(
            Migrator.LinkedEngine(versionNumber: Migrator.sqliteVersionFloor, cipherVersion: ""),
            expecting: MigrationError.cipherNotLinked,
            in: dir)
    }

    /// F9. Order. With both the version below the floor and no cipher, the version is reported.
    /// The check reads the version first, so the refusal names the version, not the cipher.
    @Test("F9: with both wrong, the version is reported before the cipher")
    func f09VersionIsCheckedBeforeCipher() throws {
        let sqliteFloor = Migrator.sqliteVersionFloor
        let engine = Migrator.LinkedEngine(versionNumber: sqliteFloor - 1, cipherVersion: "")
        let expected = MigrationError.sqliteVersionBelowFloor(linked: sqliteFloor - 1, floor: sqliteFloor)

        let thrown = thrownError {
            try Migrator.$linkedEngineOverride.withValue(engine) {
                try Migrator.checkLinkedEngine()
            }
        }
        #expect(
            (thrown as? MigrationError) == expected,
            "the live check reported \(String(describing: thrown)) before the version")

        let dir = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        try assertWiringRefuses(engine, expecting: expected, in: dir)
    }
}
