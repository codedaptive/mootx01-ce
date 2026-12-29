// RemoveInstallKeyTests+DirectoryInUse.swift
//
// removeInstallKey (R-45): while the key directory holds any entry but db.key,
// nothing is removed.
//
// Fenced behind MOOTX01_HARNESS_KEYFILE, as the key-custody API is. Run with the trait:
//
//   make test-one DIR=packages/libs/EstateEncryption \
//     SWIFT_TEST_ARGS="--traits HarnessKeyfile --filter [./]RemoveInstallKeyTests/"
//
// Test writes stay under fresh CustodyScratch UUID roots in $TMPDIR (R-317).

#if MOOTX01_HARNESS_KEYFILE

import Foundation
import Testing
@testable import EstateEncryption
import EstateEncryptionTestSupport

private typealias Migrator = EstateEncryptionMigrator
private typealias MigrationError = EstateEncryptionMigrator.MigrationError

extension RemoveInstallKeyTests {

    /// R-45: assert a refusal names `entry` and removed nothing.
    private func expectInUseAndIntact(_ scratch: CustodyScratch, key: Data, entry: String) {
        #expect(throws: MigrationError.installKeyDirectoryInUse(
            path: scratch.keyURL.path, entry: entry)) {
            try Migrator.removeInstallKey(inDirectory: scratch.keyDir, backup: scratch.backup)
        }
        #expect((try? Data(contentsOf: scratch.keyURL)) == key)
        #expect(entryExists(scratch.recordURL), "the record is left")
    }

    /// R-45: the key belongs to its directory, and the directory may hold
    /// other estates. While anything but `db.key` is there, nothing is
    /// removed; once the estate's files are gone the same call succeeds.
    @Test("a directory holding an estate refuses the removal; nothing is removed")
    func refusesWhileTheDirectoryHoldsAnEstate() throws {
        let scratch = try CustodyScratch()
        defer { scratch.cleanUp() }
        let key = try Migrator.createInstallKey(inDirectory: scratch.keyDir, backup: scratch.backup)
        let estate = scratch.keyDir.appendingPathComponent("estate.sqlite")
        try Data("x".utf8).write(to: estate)
        expectInUseAndIntact(scratch, key: key, entry: "estate.sqlite")
        try FileManager.default.removeItem(at: estate)
        try Migrator.removeInstallKey(inDirectory: scratch.keyDir, backup: scratch.backup)
        #expect(!entryExists(scratch.keyURL))
        #expect(!entryExists(scratch.recordURL))
    }

    /// R-45: WAL and journal files count as entries, empty or not.
    @Test("WAL and journal files count as entries")
    func countsWalAndJournalFiles() throws {
        let scratch = try CustodyScratch()
        defer { scratch.cleanUp() }
        let key = try Migrator.createInstallKey(inDirectory: scratch.keyDir, backup: scratch.backup)
        for name in ["estate.sqlite-wal", "estate.sqlite-journal"] {
            let sibling = scratch.keyDir.appendingPathComponent(name)
            try Data().write(to: sibling)
            expectInUseAndIntact(scratch, key: key, entry: name)
            try FileManager.default.removeItem(at: sibling)
        }
    }

    /// R-45: the entry named is the lowest by UTF-8 bytes, whatever the
    /// listing order; dotfiles and subdirectories count.
    @Test("names the lowest entry; dotfiles and directories count")
    func namesTheLowestEntryAndCountsDotfilesAndDirectories() throws {
        let scratch = try CustodyScratch()
        defer { scratch.cleanUp() }
        let key = try Migrator.createInstallKey(inDirectory: scratch.keyDir, backup: scratch.backup)
        let fm = FileManager.default
        let a = scratch.keyDir.appendingPathComponent("a.sqlite")
        let b = scratch.keyDir.appendingPathComponent("b.sqlite")
        try Data().write(to: b)
        try Data().write(to: a)
        expectInUseAndIntact(scratch, key: key, entry: "a.sqlite")
        try fm.removeItem(at: a)
        try fm.removeItem(at: b)

        let hidden = scratch.keyDir.appendingPathComponent(".hidden")
        try Data().write(to: hidden)
        expectInUseAndIntact(scratch, key: key, entry: ".hidden")
        try fm.removeItem(at: hidden)

        try fm.createDirectory(
            at: scratch.keyDir.appendingPathComponent("sub"), withIntermediateDirectories: false)
        expectInUseAndIntact(scratch, key: key, entry: "sub")
    }

    /// Order guard (SPEC § 8.6a steps 1 and 2): with a link at the key path
    /// AND another entry in the directory, the occupied key path is the error.
    @Test("an occupied key path is reported before a busy directory")
    func reportsAnOccupiedKeyPathBeforeABusyDirectory() throws {
        let scratch = try CustodyScratch()
        defer { scratch.cleanUp() }
        let target = try KeyPathOccupant.linkToFile.plant(in: scratch)
        let estate = scratch.keyDir.appendingPathComponent("estate.sqlite")
        try Data("x".utf8).write(to: estate)
        #expect(throws: MigrationError.installKeyPathOccupied(
            path: scratch.keyURL.path, kind: "symbolic link")) {
            try Migrator.removeInstallKey(inDirectory: scratch.keyDir, backup: scratch.backup)
        }
        try KeyPathOccupant.linkToFile.assertIntact(in: scratch, target: target)
        #expect(entryExists(estate))
    }

    /// R-45: a key directory that cannot be listed (mode 0300: search but no
    /// read) is `installKeyUnavailable` naming the directory, and nothing is
    /// removed. Root lists a 0300 directory, so the gate is void and skipped.
    @Test("a key directory that cannot be listed stops the removal; nothing is removed",
          .enabled(if: notRoot, rootReason))
    func unlistableDirectoryRefused() throws {
        let scratch = try CustodyScratch()
        defer { scratch.cleanUp() }
        let key = try Migrator.createInstallKey(inDirectory: scratch.keyDir, backup: scratch.backup)
        let recordBefore = try Data(contentsOf: scratch.recordURL)
        #expect(chmod(scratch.keyDir.path, 0o300) == 0)
        defer { _ = chmod(scratch.keyDir.path, 0o700) }
        #expect(throws: MigrationError.installKeyUnavailable(
            path: scratch.keyDir.path,
            detail: "list the key directory: Permission denied (os error 13)")) {
            try Migrator.removeInstallKey(inDirectory: scratch.keyDir, backup: scratch.backup)
        }
        #expect(chmod(scratch.keyDir.path, 0o700) == 0)
        #expect(try Data(contentsOf: scratch.keyURL) == key)
        #expect(try Data(contentsOf: scratch.recordURL) == recordBefore)
    }
}

#endif
