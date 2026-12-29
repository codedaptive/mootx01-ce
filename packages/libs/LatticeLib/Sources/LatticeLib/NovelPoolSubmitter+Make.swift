// NovelPoolSubmitter+Make.swift
//
// The production submitter factories (NovelPoolSubmitter.swift).

import Foundation

extension NovelPoolSubmitter {

    /// Returns a `Submitter` closure that writes pool payloads to
    /// `poolDirectory` as individual JSON files.
    ///
    /// - Parameters:
    ///   - poolDirectory: the directory that receives pool files.
    ///     Must be writable. Created lazily on first submission.
    ///   - now: clock sampled for each submission's epoch-millisecond file-name prefix.
    /// - Returns: a `@Sendable` closure suitable for
    ///   `NovelTokenCache.init(tableVersion:platform:taggerVersion:submitter:)`.
    public static func make(
        poolDirectory: URL,
        now: @escaping @Sendable () -> Date
    ) -> NovelTokenCache.Submitter {
        return { @Sendable submission in
            writeSubmission(submission, to: poolDirectory, now: now())
        }
    }

    /// Returns a `Submitter` that writes to the process-resolved default pool
    /// directory:
    ///   1. `LATTICE_POOL_DIR` env var, if set.
    ///   2. `Application Support/com.mootx01.lattice/pool/` (Apple platforms).
    ///   3. `XDG_DATA_HOME/mootx01/lattice/pool/` or
    ///      `~/.local/share/mootx01/lattice/pool/` (non-Apple).
    ///
    /// Resolves the directory once and captures it in the closure.
    /// - Parameter now: clock sampled for each submission's epoch-millisecond file-name prefix.
    public static func makeDefault(
        now: @escaping @Sendable () -> Date
    ) -> NovelTokenCache.Submitter {
        let dir = resolvePoolDirectory()
        return make(poolDirectory: dir, now: now)
    }
}
