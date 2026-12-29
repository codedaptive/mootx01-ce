import Foundation

/// The production file-semantic conformer, built on `SecureFiles`' durable
/// primitives. Bytes move through validated descriptors in FIXED-SIZE CHUNKS
/// (an estate is gigabytes — nothing here is ever resident whole); every write
/// is fsynced; the rename is `SecureFiles`-shaped (rename + parent fsync).
public struct SecureFileMigration: FileMigrationAuthority {

    public init() {}

    public func copyMainToIncoming(source: URL, incoming: URL) async throws -> String {
        try FileManager.default.createDirectory(
            at: incoming.deletingLastPathComponent(), withIntermediateDirectories: true,
            attributes: [.posixPermissions: 0o700]
        )
        // Single-pass streaming copy: the returned digest describes exactly
        // the bytes written, so no second read can be raced against the copy.
        return try SecureFiles.streamingCopyDigestHex(from: source, to: incoming)
    }

    public func digestOf(url: URL) async throws -> String {
        try SecureFiles.streamingDigestHex(of: url)
    }

    public func atomicRenameIntoCanonical(incoming: URL, canonical: URL) async throws {
        try FileManager.default.createDirectory(
            at: canonical.deletingLastPathComponent(), withIntermediateDirectories: true,
            attributes: [.posixPermissions: 0o700]
        )
        guard rename(incoming.path, canonical.path) == 0 else {
            throw DaemonProviderError.hygieneViolation(.unopenable)
        }
        // The most durability-load-bearing fsync here: this is the
        // rename that makes an estate canonical, and the crash matrix
        // assumes it is durable before the receipt is finalized. Checked, so a
        // parent that cannot be synced fails the migration instead of leaving
        // a canonical estate that may not survive a power loss.
        try SecureFiles.fsyncParentDirectory(of: canonical)
    }

    public func quarantineCanonical(canonical: URL, quarantineDirectory: URL) async throws {
        try FileManager.default.createDirectory(
            at: quarantineDirectory, withIntermediateDirectories: true,
            attributes: [.posixPermissions: 0o700]
        )
        let destination = quarantineDirectory.appendingPathComponent(canonical.lastPathComponent)
        guard rename(canonical.path, destination.path) == 0 else {
            throw DaemonProviderError.hygieneViolation(.unopenable)
        }
        // Quarantine is a recovery artifact: if its directory entry is not
        // durable, a power loss can lose the very copy an operator was told to
        // inspect. Both parents are synced — the destination's (the new entry)
        // and the source's (the removed entry).
        try SecureFiles.fsyncParentDirectory(of: destination)
        try SecureFiles.fsyncParentDirectory(of: canonical)
    }

    public func preserveBackup(source: URL, backupDirectory: URL) async throws {
        try FileManager.default.createDirectory(
            at: backupDirectory, withIntermediateDirectories: true,
            attributes: [.posixPermissions: 0o700]
        )
        let destination = backupDirectory.appendingPathComponent(source.lastPathComponent)
        // O_EXCL inside the streaming copy: a backup that already exists is
        // NOT overwritten — the immutable-backup contract means a second
        // attempt refuses rather than replacing recoverable material.
        _ = try SecureFiles.streamingCopyDigestHex(from: source, to: destination)
    }
}
