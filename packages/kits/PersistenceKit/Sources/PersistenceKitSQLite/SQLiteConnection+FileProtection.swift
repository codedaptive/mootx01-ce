// SQLiteConnection+FileProtection.swift
//
// File guards and protection: Data Protection, the 0600 lock, symlink and orphan refusals.

import Foundation
import EstateEncryption
import MootProductIdentity
import OSLog
import SubstrateTypes
import SQLCipher
import PersistenceKit
import PersistenceKitSQLiteConfig

extension SQLiteConnection {
    /// Apple Data Protection, then the owner-only (0600) lock on the main file,
    /// `-wal` and `-shm`. Both are best-effort: a missing sidecar is the normal case.
    ///
    /// Data Protection: the OS stores the estate encrypted at rest under a Secure
    /// Enclave-derived key (the device passcode is the root secret). This layers
    /// Apple-native Data Protection on top of the SQLCipher whole-file key (when one
    /// is set); SQLCipher is the only whole-file cipher here. Core Data is bypassed
    /// per PERSISTENCEKIT_SPEC invariant I-2, so the protection class Core Data would
    /// otherwise request via NSPersistentStoreFileProtectionKey is set directly.
    ///
    /// 0600: the default SQLite creation mode is 0644 (world-readable), which lets
    /// any process read the file with sqlite3. 0600 blocks other users; for
    /// same-user AI agent subprocesses, the instruction-file prohibition ("NEVER
    /// touch the database directly") is the primary defense, and SQLCipher (Mode 3)
    /// makes raw reads return ciphertext.
    static func protectEstateFiles(at url: URL) {
        applyDataProtection(to: url)
        for suffix in ["", "-wal", "-shm"] {
            try? FileManager.default.setAttributes(
                [.posixPermissions: 0o600], ofItemAtPath: url.path + suffix)
        }
    }

    /// Symlink refusal: reject a symlink at the DB path. This is the one
    /// shared guard, called by `init`, `reopen()`, and the admission open
    /// (`SQLiteStorage.admit(configuration:)`).
    ///
    /// A symlink at the database location can redirect SQLite writes to an
    /// arbitrary file (e.g. /etc/passwd or another estate's SQLite). Refuse
    /// before opening. `resourceValues(forKeys:)` uses `lstat` semantics
    /// when asked for `isSymbolicLink` — it does NOT follow the symlink,
    /// so it correctly identifies the symlink itself rather than its target.
    /// Non-existent paths return `.resourceNotFound` or a missing key; both
    /// are safe to ignore (new-file creation path).
    ///
    /// A fresh URL is constructed from the path because NSURL may cache
    /// resource values per instance; the guard must observe the CURRENT
    /// filesystem state at each open, not the state at `init` time.
    ///
    /// Apple Data Protection (applied by `protectEstateFiles(at:)` in every
    /// writable open's setup) covers the DB file
    /// and its WAL sidecars at rest under the Secure Enclave key. This guard
    /// addresses the symlink-redirection attack surface, which is
    /// orthogonal to at-rest encryption.
    static func refuseSymlink(at url: URL, operation: String) throws {
        let current = URL(fileURLWithPath: url.path)
        if let attrs = try? current.resourceValues(forKeys: [.isSymbolicLinkKey]),
           attrs.isSymbolicLink == true {
            throw StorageError.backendError(
                underlying: "sqlite \(operation): refusing to open \(url.lastPathComponent) " +
                            "— path is a symbolic link. Pre-planted symlinks are a " +
                            "security risk."
            )
        }
    }

    /// Pre-encryption orphan refusal (R-93, ESTATEENCRYPTION_SPEC § 4.1).
    ///
    /// Calls `EstateEncryptionMigrator.checkPreEncryptionOrphan(at:)` and rethrows
    /// its refusal as `StorageError.backendError`, carrying the guard's own
    /// description. The text is the guard's, so it names the aside and tells the
    /// operator how to put the estate back; this helper adds no wording.
    ///
    /// The guard refuses when `<url>.pre-encryption` exists and `url` is either
    /// absent or a zero-length regular file. Any other entry at `url`, including a
    /// non-empty file, passes. An estate moved aside for encryption and not yet put
    /// back would otherwise be silently replaced by an empty estate on open; a
    /// zero-length `url` beside the aside would be opened as a new, empty estate
    /// and the aside's contents stranded. Every entry point
    /// that is about to open or create the file at `url` calls this before it
    /// writes anything.
    static func refusePreEncryptionOrphan(at url: URL) throws {
        do {
            try EstateEncryptionMigrator.checkPreEncryptionOrphan(at: url)
        } catch {
            throw StorageError.backendError(underlying: String(describing: error))
        }
    }

    /// Best-effort application of Apple Data Protection to the database file.
    ///
    /// Sets `completeUntilFirstUserAuthentication`: the OS stores the file
    /// encrypted at rest under a Secure Enclave-derived key, while keeping it
    /// accessible to the resident/background process after the first device
    /// unlock (so background work — dreaming, sync — is not locked out). Failure
    /// is non-fatal: on a volume or platform without Data Protection support
    /// (for example a development Mac running `swift test` without the
    /// `com.apple.developer.default-data-protection` entitlement) the attribute
    /// is simply not enforced. The shipping app's entitlement default is what
    /// makes the OS honor protection for this file and for the `-wal`/`-shm`
    /// sidecars SQLite creates on first write (they inherit the app's default
    /// protection class).
    private static func applyDataProtection(to url: URL) {
        let attributes: [FileAttributeKey: Any] = [
            .protectionKey: FileProtectionType.completeUntilFirstUserAuthentication
        ]
        try? FileManager.default.setAttributes(attributes, ofItemAtPath: url.path)
    }
}
