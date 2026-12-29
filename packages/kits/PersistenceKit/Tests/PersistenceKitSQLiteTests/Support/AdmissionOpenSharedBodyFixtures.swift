// AdmissionOpenSharedBodyFixtures.swift
// AdmissionOpenTests setup: the shared G3/G5/G7 bodies run plaintext and keyed.

import CryptoKit
import Foundation
import PersistenceKit
@testable import PersistenceKitSQLite
import PersistenceKitSQLiteConfig
import PersistenceKitTestSupport
import SQLCipher
import SubstrateTypes
import Testing

// MARK: - Shared bodies

/// G3 / G7: a refused admission of a rollback-journal file. Admit, read the
/// ledger and the catalog, close without `activate()`; the file is byte-identical,
/// keeps its journal format, and gains no sidecar.
func refusedAdmissionLeavesRollbackJournalFileByteIdentical(keyed: Bool) async throws {
    let url = PersistenceScratchDirectory.url("rollback.sqlite")
    try rawFixture(at: url, keyHex: keyed ? fullDatabaseKeyHex : nil, legacyFixture)
    let head = try Data(contentsOf: url).prefix(16)
    if keyed {
        try #require(head != admissionOpenPlaintextMagic, "precondition: the keyed fixture is ciphertext")
    } else {
        try #require(head == admissionOpenPlaintextMagic, "precondition: the fixture is plaintext SQLite")
        try #require(try headerFormatBytes(url) == [1, 1], "precondition: the fixture is rollback-journal (01 01)")
    }
    try #require(sidecars(url).isEmpty, "precondition: the fixture has no sidecar")
    let before = try sha256(url.path)

    let admitted = try #require(try SQLiteStorage.admit(configuration: admissionOpenConfiguration(url, keyed: keyed)))
    let expectedState: SQLiteEstateFileState = keyed ? .ciphertext : .plaintext(journal: .rollback)
    #expect(admitted.admittedFileState == expectedState)
    #expect(try await admitted.schemaLedgerVersion(for: "legacy") == .version(3))
    #expect(try await admitted.tableExists("legacy"))
    await admitted.close()

    #expect(try sha256(url.path) == before, "a refused admission must leave the file byte-identical")
    if !keyed {
        #expect(try headerFormatBytes(url) == [1, 1], "the header must still read 01 01 (rollback journal)")
    }
    #expect(sidecars(url).isEmpty, "no -wal, -shm or -journal may be created; found \(sidecars(url))")
}

/// G5 / G7: `admit` on a file that is absent in an existing directory.
func admitOnAbsentFileReturnsNilAndCreatesNothing(keyed: Bool) throws {
    let dir = try PersistenceScratchDirectory.directory("absent-file")
    let url = dir.appendingPathComponent("estate.sqlite")
    let admitted = try SQLiteStorage.admit(configuration: admissionOpenConfiguration(url, keyed: keyed))
    #expect(admitted == nil, "nothing is at the path, so admit returns nil")
    #expect(!FileManager.default.fileExists(atPath: url.path), "admit must not create the file")
    #expect(try FileManager.default.contentsOfDirectory(atPath: dir.path).isEmpty,
            "admit must create nothing in the directory (no sidecar, no key)")
}

/// G5 / G7: `admit` on a path whose parent directory is absent.
func admitUnderAbsentParentReturnsNilAndCreatesNothing(keyed: Bool) throws {
    let dir = try PersistenceScratchDirectory.directory("absent-parent")
    let parent = dir.appendingPathComponent("missing")
    let url = parent.appendingPathComponent("estate.sqlite")
    let admitted = try SQLiteStorage.admit(configuration: admissionOpenConfiguration(url, keyed: keyed))
    #expect(admitted == nil, "nothing is at the path, so admit returns nil")
    #expect(!FileManager.default.fileExists(atPath: parent.path), "admit must not create the parent directory")
    #expect(!FileManager.default.fileExists(atPath: url.path), "admit must not create the file")
}
