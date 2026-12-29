/// A violated filesystem hygiene invariant.
public enum HygieneViolation: String, Sendable, Equatable {
    /// A path component resolved to a symbolic link (`O_NOFOLLOW` refused it).
    case symlink
    /// The opened file has more than one hard link.
    case hardLink = "hard-link"
    /// The opened descriptor is not a regular file.
    case notRegularFile = "not-regular-file"
    /// A parent directory is not owned by the effective uid.
    case foreignOwner = "foreign-owner"
    /// A parent directory is group- or other-writable.
    case permissiveMode = "permissive-mode"
    /// The file could not be opened or created at all.
    case unopenable
}
