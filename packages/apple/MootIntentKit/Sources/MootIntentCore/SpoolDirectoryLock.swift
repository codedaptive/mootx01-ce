import Foundation
#if canImport(Darwin)
import Darwin
#elseif canImport(Glibc)
import Glibc
#endif

// MARK: - SpoolDirectoryLock
//
// An exclusive flock on a spool directory, held around one enqueue's seed read,
// stamp and write, and around the drain's reclaim. Two enqueuers can overlap:
// two Share Extension processes, or two spool values in one process
// (ShareViewController builds a new groupSpool() per share). Without the lock
// both could seed from the same pending set and emit equal stamps. The reclaim
// moves jobs from claim/ and cur/ back to new/, the only backward move in the
// spool; the seed read lists new/, claim/ and cur/ in the forward order and
// could miss a job moving backward, so the reclaim takes the same lock.
//
// flock locks belong to an open file description, so each call opens the
// directory itself: that open excludes every other call, in this process and
// in others. The acquire blocks the calling thread until the lock is free, so
// it waits out the read and write of the holder and of any waiter that gets
// the lock before it.

enum SpoolDirectoryLock {

    /// Runs `body` while holding an exclusive flock on `directory`. Throws a
    /// `POSIXError` when the directory cannot be opened or locked.
    static func withLock<T>(on directory: URL, _ body: () async throws -> T) async throws -> T {
        let fd = open(directory.path, O_RDONLY)
        guard fd >= 0 else { throw posixError() }
        defer { close(fd) }
        while flock(fd, LOCK_EX) != 0 {
            guard errno == EINTR else { throw posixError() }
        }
        defer { flock(fd, LOCK_UN) }
        return try await body()
    }

    /// The POSIX error the failed call left in `errno`.
    private static func posixError() -> POSIXError {
        POSIXError(POSIXErrorCode(rawValue: errno) ?? .EIO)
    }
}
