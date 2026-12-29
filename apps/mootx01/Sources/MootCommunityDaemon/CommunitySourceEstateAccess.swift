// CommunitySourceEstateAccess.swift
// Production SourceEstateAccess for the census identity tier: the actor's stored state and init.
//
// DefaultEstateMigrator uses SourceEstateAccess for:
//   - openExclusive: quiesce the source estate (exclusive lock; no new writers)
//   - checkpointTruncate: fold WAL into main, truncate WAL to zero
//   - verifyEmptyWAL: file-level proof the WAL is empty (absence-of-error ≠ proof)
//   - readIdentity: read estate_uuid, schema_version, anchor counts
//   - close: release the exclusive lock and close the connection
//   - verifyReadOnlyOpen: open destination read-only, run integrity_check, read identity
//
// WHY RAW SQLCipher API:
// SQLiteConnection (PersistenceKitSQLite) is internal to its module.
// SQLiteStorage exposes a high-level `async Storage` surface but does not expose
// `PRAGMA locking_mode=EXCLUSIVE`, `PRAGMA wal_checkpoint(TRUNCATE)`, or raw
// prepared-statement reads of arbitrary tables. This conformer needs all three,
// so it reaches below the high-level API by importing SQLCipher (the SQLCipher
// package, packages/libs/SQLCipher) and using the C API directly.
//
// KEY DISCIPLINE:
// The 32-byte raw key is injected as `Data?` at construction — nil for plaintext
// estates, non-nil for SQLCipher full-database-encrypted estates. This module
// never touches the Keychain; the caller (census observer, test) supplies the key.
// The hex conversion (`map { String(format: "%02x", $0) }.joined`) stays local
// to the two sites that need it (exclusive open, verifyReadOnlyOpen) and the
// hex string is never logged or stored.
// Keyed opens require an active cipher on main immediately after PRAGMA key.
// An inactive cipher throws EstateEncryptionMigrator.MigrationError.cipherInactive;
// cipher-status errors pass through unchanged, and the refused handle is closed.
//
// CORE-01 enforcement:
// openExclusive does NOT pass SQLITE_OPEN_CREATE — the file MUST exist.
// Creating a new file would violate CORE-01 (empty path ≠ permission to replace).

import Foundation
import MootDaemonProvider

/// Production `SourceEstateAccess` conformer for the census identity tier.
///
/// Provides raw SQLite-semantic access to a source estate file via the
/// SQLCipher C API. Used by `DefaultEstateMigrator` to quiesce the source
/// (exclusive open + truncating WAL checkpoint), read its identity (UUID,
/// schema version, anchor counts), and verify the copy (read-only open +
/// integrity check).
///
/// ## Concurrency
/// Actor-isolated. The `sqlite3*` handle is accessed only on this actor's
/// executor. All operations are synchronous C API calls that complete without
/// external blocking; actor serialization prevents concurrent handle access.
///
/// ## Key injection
/// `keyBytes: Data?` is nil for plaintext estates, 32 bytes for SQLCipher
/// full-database-encrypted estates. Never logs key material.
public actor CommunitySourceEstateAccess: SourceEstateAccess {

    // MARK: - Injected state

    /// Absolute path to the estate's main `.sqlite` file.
    let estateURL: URL

    /// Raw SQLCipher key bytes, or `nil` for plaintext estates.
    /// 32 bytes for Mode 3 / FullDatabase key. Never stored as hex.
    let keyBytes: Data?

    // MARK: - Actor-isolated connection state

    /// The open SQLite connection, or `nil` when closed.
    /// Non-nil only between `openExclusive` and `close`.
    var handle: OpaquePointer?

    // MARK: - Init

    /// Create an access object for the estate at `estateURL`.
    ///
    /// - Parameters:
    ///   - estateURL: Absolute path to the estate's `.sqlite` file.
    ///   - keyBytes: 32-byte SQLCipher key for encrypted estates, or `nil`
    ///     for plaintext estates. This module never derives or stores the key.
    public init(estateURL: URL, keyBytes: Data?) {
        self.estateURL = estateURL
        self.keyBytes = keyBytes
    }
}
