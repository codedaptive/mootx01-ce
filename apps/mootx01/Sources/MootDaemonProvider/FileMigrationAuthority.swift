import Foundation

/// File-semantic migration operations. DELIBERATELY has no delete primitive:
/// source deletion is unexpressible through this seam.
/// The default production conformer is `SecureFileMigration`.
public protocol FileMigrationAuthority: Sendable {
    /// Copy the CLOSED main database file into the incoming directory;
    /// fsync the file and its directory; return the copy's SHA-256 hex.
    /// Only the main file — never `-wal`, never `-shm`.
    func copyMainToIncoming(source: URL, incoming: URL) async throws -> String
    /// SHA-256 hex of the file at `url`.
    func digestOf(url: URL) async throws -> String
    /// `rename(2)` the incoming copy into the canonical location; fsync the
    /// canonical parent directory.
    func atomicRenameIntoCanonical(incoming: URL, canonical: URL) async throws
    /// Move the canonical file aside into the transaction-named quarantine
    /// directory. A RENAME — never an unlink.
    func quarantineCanonical(canonical: URL, quarantineDirectory: URL) async throws
    /// Copy the source into the immutable backup directory (source retained;
    /// the backup is the recoverable artifact).
    func preserveBackup(source: URL, backupDirectory: URL) async throws
}
