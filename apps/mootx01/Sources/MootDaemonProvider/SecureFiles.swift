import Foundation

/// Hygiene-validated filesystem primitives. Public so the tests
/// can drive each refusal directly rather than trusting a comment.
public enum SecureFiles {

    /// Create (0o700) and validate the directory chain down to `directory`.
    ///
    /// Pre-existing intermediate directories (the system-owned container
    /// spine) are left as they are; the FINAL directory — the one that will
    /// hold the lock and state files — is validated: owned by the effective
    /// uid, no group/other write.
    ///
    /// - Throws: `DaemonProviderError.hygieneViolation`.
    public static func ensureProviderDirectory(_ directory: URL) throws {
        do {
            try FileManager.default.createDirectory(
                at: directory, withIntermediateDirectories: true,
                attributes: [.posixPermissions: 0o700]
            )
        } catch {
            throw DaemonProviderError.hygieneViolation(.unopenable)
        }
        var status = stat()
        guard lstat(directory.path, &status) == 0 else {
            throw DaemonProviderError.hygieneViolation(.unopenable)
        }
        guard (status.st_mode & S_IFMT) == S_IFDIR else {
            // A symlink or file where the provider directory should be.
            throw DaemonProviderError.hygieneViolation(.symlink)
        }
        guard status.st_uid == geteuid() else {
            throw DaemonProviderError.hygieneViolation(.foreignOwner)
        }
        guard status.st_mode & 0o022 == 0 else {
            throw DaemonProviderError.hygieneViolation(.permissiveMode)
        }
    }

    /// The I/O chunk size for every BOUNDED (streaming) path in `SecureFiles+Streaming.swift`: 256 KiB.
    /// Large enough that syscall overhead is irrelevant beside SHA-256 work,
    /// small enough that peak resident memory is a constant regardless of
    /// estate size — a multi-gigabyte estate must never be slurped into RAM.
    public static let streamChunkBytes = 256 * 1024
}
