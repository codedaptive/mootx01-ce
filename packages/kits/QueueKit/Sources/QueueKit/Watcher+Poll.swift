// Watcher+Poll.swift
//
// The 200 ms poll watcher: the Linux fallback and the watcher on other platforms.

import Foundation

extension Watcher {
    // ── Poll fallback: all non-Darwin non-Linux platforms, and Linux fallback ─

    /// 200 ms poll fallback.
    ///
    /// Takes a first snapshot of the directory, calls `onChange` once, then
    /// scans on a fixed cadence and calls `onChange` again whenever the snapshot
    /// differs from the previous tick. Used:
    ///   - On Linux when inotify is unavailable (watch-limit exhausted,
    ///     unsupported filesystem).
    ///   - On non-Darwin non-Linux platforms as the sole directory watcher.
    ///
    /// Correct and always works. A change is seen at the next tick, so latency
    /// is at most one 200 ms interval (100 ms on average). Returns normally
    /// when the task is cancelled, including while it sleeps between ticks.
    /// Rethrows the first error `onChange` throws.
    static func watchPoll(
        at dir: URL,
        onChange: @escaping @Sendable () async throws -> Void
    ) async throws {
        let fm = FileManager.default
        // The first snapshot is the baseline each later tick diffs against. It is
        // taken before the first onChange call, so a job written during that call
        // differs from the baseline and the next tick reports it.
        var lastSnapshot: Set<String> = Set(
            (try? fm.contentsOfDirectory(atPath: dir.path)) ?? [])
        try await onChange()
        while !Task.isCancelled {
            do {
                try await Task.sleep(nanoseconds: 200_000_000)  // 200 ms poll cadence
            } catch is CancellationError {
                // Cancellation during the sleep ends the watch with a normal
                // return. The catch is narrowed to CancellationError so that any
                // other error still propagates.
                return
            }
            let current = Set(
                (try? fm.contentsOfDirectory(atPath: dir.path)) ?? [])
            if current != lastSnapshot {
                lastSnapshot = current
                try await onChange()
            }
        }
    }
}
