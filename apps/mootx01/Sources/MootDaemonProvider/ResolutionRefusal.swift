/// Refusal classification for a resolved-bookmark target. The
/// classifier is an EXISTENCE ORACLE and nothing more: EPERM means an
/// existing thing denied us, ENOENT means the path vacated, ELOOP means a
/// symlink — no classification ever carries the foreign path itself.
public enum ResolutionRefusal: String, Sendable, Equatable {
    /// The resolved URL is not byte-equal to the candidate URL the provider
    /// derived INDEPENDENTLY in census. Path from an envelope is never
    /// authority; a mismatch is a terminal refusal.
    case pathMismatch = "path-mismatch"
    /// fd identity or content digest disagrees with the census record.
    case identityMismatch = "identity-mismatch"
    /// The terminal component is a symbolic link (ELOOP under O_NOFOLLOW).
    case symlink
    /// The path no longer exists (ENOENT — the one absence answer).
    case vacated
    /// An existing object denied access (EPERM/EACCES).
    case accessDenied = "access-denied"
}
