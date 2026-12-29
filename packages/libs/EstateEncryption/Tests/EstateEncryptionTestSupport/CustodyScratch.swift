// CustodyScratch.swift
//
// Shared by the key-custody tests, unit and integration. The key-custody API
// it names is fenced behind MOOTX01_HARNESS_KEYFILE, so this file is too, and it reaches that
// API with `@testable import`: a build without the trait never compiles it.

#if MOOTX01_HARNESS_KEYFILE

import Foundation
import Testing
@testable import EstateEncryption

private typealias Migrator = EstateEncryptionMigrator

/// One test's scratch area: a key directory and a backup folder under a
/// fresh UUID directory in the temporary directory.
public struct CustodyScratch: Sendable {
    public let root: URL
    public let keyDir: URL
    public let backupFolder: URL
    public var backup: EstateEncryptionMigrator.InstallKeyBackup { .directory(backupFolder) }
    public var keyURL: URL { Migrator.installKeyURL(inDirectory: keyDir) }
    public var recordURL: URL {
        backupFolder.appendingPathComponent(
            Migrator.installKeyBackupRecordName(forDirectory: keyDir))
    }

    public init() throws {
        root = FileManager.default.temporaryDirectory
            .appendingPathComponent("ee-keycustody-\(UUID().uuidString)", isDirectory: true)
        keyDir = root.appendingPathComponent("estates", isDirectory: true)
        backupFolder = root.appendingPathComponent("key-backup", isDirectory: true)
        try FileManager.default.createDirectory(at: keyDir, withIntermediateDirectories: true)
    }

    /// Write a backup record by hand in the documented format (32 key bytes,
    /// then the key directory path in UTF-8), folder 0700, record 0600. Done
    /// independently of the library so the format itself is under test.
    public func writeRecord(_ key: Data, forPath path: String? = nil) throws {
        if !FileManager.default.fileExists(atPath: backupFolder.path) {
            try FileManager.default.createDirectory(at: backupFolder, withIntermediateDirectories: false)
        }
        #expect(chmod(backupFolder.path, 0o700) == 0)
        var contents = key
        // `keyDir` is absolute with no `.`, `..` or trailing slash, so its
        // `path` is already the lexical form the record carries.
        contents.append(contentsOf: Array((path ?? keyDir.path).utf8))
        try contents.write(to: recordURL)
        #expect(chmod(recordURL.path, 0o600) == 0)
    }

    public func cleanUp() {
        // Restore owner access so the tree can be removed after chmod 000.
        _ = chmod(keyURL.path, 0o600)
        try? FileManager.default.removeItem(at: root)
    }
}

#endif
