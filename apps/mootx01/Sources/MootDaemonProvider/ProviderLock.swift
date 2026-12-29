import Foundation

// MARK: - Provider root, filesystem hygiene, and the exclusive lock
//
// the provider root comes EXCLUSIVELY from the injected App Group
// resolver. There is no argv, environment, cwd, or descriptor-derived root.
//
// every open of the root, lock, or a state file uses
// O_NOFOLLOW|O_CLOEXEC; parents must be owned by the effective uid with no
// group/other write; every opened descriptor must be a regular file with link
// count 1 (the one-use journal open pattern, applied to every state file).
//
// the exclusive flock is held BEFORE any Keychain mint, estate
// lifecycle request, bind, or descriptor publication. The race loser exits
// with zero side-effect callbacks.

/// Acquires the exclusive provider lock.
public enum ProviderLock {

    /// Open the lock file with full hygiene validation and take
    /// `flock(LOCK_EX | LOCK_NB)`.
    ///
    /// `flock` contention is judged per open file description, so two
    /// processes AND two independent opens in one process both contend —
    /// which is what lets the in-process race tests prove the same property
    /// the two-shell live proof re-proves across processes.
    ///
    /// - Parameters:
    ///   - url: The lock file location.
    ///   - context: The layout context that produced `url`. The
    ///     default is `.proof` — FAIL-CLOSED: an acquisition that does not
    ///     positively claim the production layout can never license a
    ///     production-credential mint. Callers with a resolved
    ///     `ProviderRootLayout` pass `layout.context`.
    /// - Returns: The held lock handle.
    /// - Throws: `DaemonProviderError.lockUnavailable` when another holder
    ///   exists (the caller is the race loser and must perform no further
    ///   side effect); `DaemonProviderError.hygieneViolation` on any hygiene-rule
    ///   failure.
    public static func acquire(
        at url: URL, context: ProviderLayoutContext = .proof
    ) throws -> ProviderLockHandle {
        let fd = try SecureFiles.openValidated(url, flags: O_RDWR, create: true)
        guard flock(fd, LOCK_EX | LOCK_NB) == 0 else {
            let failure = errno
            close(fd)
            if failure == EWOULDBLOCK { throw DaemonProviderError.lockUnavailable }
            throw DaemonProviderError.hygieneViolation(.unopenable)
        }
        return ProviderLockHandle(fileDescriptor: fd, layoutContext: context)
    }
}
