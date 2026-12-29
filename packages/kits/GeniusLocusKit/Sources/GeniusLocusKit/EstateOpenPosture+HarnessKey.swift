// EstateOpenPosture+HarnessKey.swift
//
// Harness builds only: the key file beside the database.
// Part of EstateOpenPosture; the rule it serves is in EstateOpenPosture.swift.

import EstateEncryption
import Foundation
import MootProductIdentity
import OSLog
import PersistenceKit

#if canImport(Security)
import Security
#endif
#if canImport(LocalAuthentication)
import LocalAuthentication
#endif
#if canImport(PersistenceKitSQLite)
import PersistenceKitSQLite
#endif

extension EstateOpenPosture {

    #if MOOTX01_HARNESS_KEYFILE
    /// HARNESS ONLY: the key file beside the databases (EstateEncryption's
    /// install key), or nil when nothing is at the key path.
    ///
    /// Read with the harness pair's `loadOrCreateInstallKey` (EstateEncryption
    /// § 8.8), which keeps no backup because the harness deletes its scratch
    /// estates minutes later. It is reached only when something is at the key
    /// path, so it reads that entry: a link, directory or other entry is a
    /// loud `installKeyPathOccupied` (K-3), a short file `installKeyMalformed`.
    /// It creates a key only if the entry vanished between the check here and
    /// its own `lstat`.
    public static func harnessInstallKey(for databaseURL: URL) throws -> Data? {
        guard harnessKeyPathOccupied(databaseURL) else { return nil }
        return try EstateEncryptionMigrator.loadOrCreateInstallKey(
            inDirectory: databaseURL.deletingLastPathComponent())
    }

    /// HARNESS ONLY: whether anything (a file, a link, a directory) is at the
    /// key path beside `databaseURL`, by `lstat`, never following a link. A
    /// path that cannot be inspected counts as occupied, so the harness pair
    /// reports it rather than the Keychain being consulted beside it. The same
    /// test the Rust twin's `key_path_occupied` applies.
    static func harnessKeyPathOccupied(_ databaseURL: URL) -> Bool {
        let path = EstateEncryptionMigrator.installKeyURL(
            inDirectory: databaseURL.deletingLastPathComponent()).path
        var info = stat()
        if lstat(path, &info) == 0 { return true }
        return errno != ENOENT
    }
    #endif
}
