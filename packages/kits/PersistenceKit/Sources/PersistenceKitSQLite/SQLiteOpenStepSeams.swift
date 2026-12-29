// SQLiteOpenStepSeams.swift
//
// Test seams inside the admission open (internal, DEBUG builds only).

import Foundation

#if DEBUG
/// Points inside `admit` where a test acts on the file
/// system between two steps, so a race the call must survive happens at a fixed
/// point instead of by timing (the Rust port's twin is `SqliteOpenStep` with
/// `SqliteStorage::with_open_step_hook`). Internal, reached only through
/// `@testable import`, never public. A seam is registered for one estate path and
/// runs only inside a call for that path, so tests that run in parallel never
/// see each other's seams (Swift Testing runs them on a shared pool of threads,
/// so the Rust port's per-thread hook has no Swift equivalent). Compiled only in
/// DEBUG builds, as the Rust twin is only under
/// `cfg(any(test, feature = "test-support"))`: a Release build has neither the
/// registry nor the lookup in `admit`.
final class SQLiteOpenStepSeams: @unchecked Sendable {

    /// Where a seam runs (the Rust port's `SqliteOpenStep` case in parentheses).
    enum Step: Hashable, Sendable {
        /// `admit`, on every pass: the file is open and classified for the key
        /// decision; next come the second zero-length-main / `-wal` check, the
        /// key, then the first SQL (`AdmissionBeforeFirstSql`). Receives the
        /// estate URL.
        case admissionBeforeFirstSQL
    }

    /// The one registry `admit` consults.
    static let shared = SQLiteOpenStepSeams()

    private let lock = NSLock()
    /// Guarded by `lock`. Keyed by the estate path (`URL.path`) of the
    /// configuration the call was given.
    private var seams: [String: [Step: @Sendable (URL) -> Void]] = [:]

    /// Registers `body` to run at `step` inside every call for `estate`,
    /// replacing the seam already registered there.
    func register(_ step: Step, estate: URL, _ body: @escaping @Sendable (URL) -> Void) {
        lock.withLock { seams[estate.path, default: [:]][step] = body }
    }

    /// Removes every seam registered for `estate`.
    func clear(estate: URL) {
        lock.withLock { seams[estate.path] = nil }
    }

    /// Runs the seam registered at `step` for `estate`, if there is one, with
    /// `url`, outside the lock.
    func run(_ step: Step, estate: URL, with url: URL) {
        let body = lock.withLock { seams[estate.path]?[step] }
        body?(url)
    }
}
#endif
