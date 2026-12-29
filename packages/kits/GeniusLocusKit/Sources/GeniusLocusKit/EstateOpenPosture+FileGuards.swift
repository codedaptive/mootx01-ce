// EstateOpenPosture+FileGuards.swift
//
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

    /// True when `lstat` on the path itself (a link is not followed) says a
    /// regular file of length zero with more than one link: the file
    /// EstateEncryption classifies `.ciphertext` under R-55 rather than
    /// `.empty`. A path that cannot be inspected answers false and is left to
    /// the classifier, which calls it `.ciphertext` and so never a new estate.
    static func isEmptyFileWithOtherLinks(_ databaseURL: URL) -> Bool {
        var info = stat()
        guard lstat(databaseURL.path, &info) == 0 else { return false }
        return (info.st_mode & S_IFMT) == S_IFREG && info.st_size == 0 && info.st_nlink > 1
    }

    /// Refuses a path whose canonical estate file is absent, or is a zero-length regular
    /// file, while its `<name>.pre-encryption` aside is present (R-93, EstateEncryption
    /// Caller duty 12). A failed swap left the plaintext original in that aside, so a new
    /// estate created at the canonical path would hide it. The file is inspected with
    /// `lstat`, so a symbolic link at that path is not the file and is not refused. Both
    /// opens and key calls run this first, before any key is probed, read or created.
    ///
    /// The guard throws only `MigrationError.preEncryptionOrphan`, and that is mapped
    /// to `Error.preEncryptionOrphan` carrying the aside's path, which is the path the
    /// guard looked at. The `do` has no catch-all on purpose: an error other than the
    /// one the guard throws would propagate unchanged, and nothing here would reword it.
    static func refusePreEncryptionOrphan(_ databaseURL: URL) throws {
        do {
            try EstateEncryptionMigrator.checkPreEncryptionOrphan(at: databaseURL)
        } catch EstateEncryptionMigrator.MigrationError.preEncryptionOrphan(let recovery) {
            throw Error.preEncryptionOrphan(databaseURL: databaseURL, recovery: recovery)
        }
    }

    static func refuseNewEstateInsideInstallTree(_ databaseURL: URL) throws {
        switch fileState(at: databaseURL) {
        case .absent, .empty:
            do throws(EstateCatalogError) {
                try EstateCatalog.refuseInsideInstallTree(databaseURL.deletingLastPathComponent())
            } catch {
                throw Error.newEstateRefused(error)
            }
        case .plaintext, .ciphertext:
            return
        }
    }
}
