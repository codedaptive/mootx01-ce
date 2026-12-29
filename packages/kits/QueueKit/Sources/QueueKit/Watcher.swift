// Watcher.swift
//
// Directory-change wake source for FilesystemBackend.watch().
//
// Platform strategy:
//   Darwin  — DispatchSource.makeFileSystemObjectSource (kqueue VNODE),
//             event-driven, O(µs) latency. No external dependency.
//   Linux   — inotify (inotify_init1 / inotify_add_watch / poll+read) by
//             default, with automatic 200 ms poll fallback when inotify
//             cannot be established (watch-limit exhausted,
//             `EMFILE`/`ENOMEM`, filesystem that doesn't support inotify).
//   Other   — 200 ms poll (the same fallback used by Linux on setup failure).
//
// Contract: invoke `onChange` whenever the watched directory's contents may
// have changed. Spurious wakes are allowed; drainAvailable(limit:) is the
// authority on what is actually claimable. Every platform attaches its watch
// first and then calls `onChange` once (SPEC B-3, attach before the initial
// drain), so a job written before the attach is seen by that call and a job
// written after it raises a change. When the calling Task is cancelled, the
// watch ends and returns normally unless `onChange` throws (SPEC B-3,
// cancellation). The first error thrown by `onChange`, of any type, ends the
// watch with that error (SPEC B-3, fail-closed drain); FilesystemBackend.watch
// normalises a cancellation-time CancellationError into a normal return.

import Foundation

#if canImport(Darwin)
import Darwin
#elseif canImport(Glibc)
import Glibc
#endif

enum Watcher {
    /// Watch a directory for content changes. Calls `onChange` once after the
    /// watch has attached, then once per detected change.
    ///
    /// Calls to `onChange` are serialized: it never runs concurrently with
    /// itself. A change that arrives during a call is reported by a later call.
    ///
    /// Cancelling the calling Task is not an error: on cancellation the watch
    /// returns normally unless `onChange` throws. The first error `onChange`
    /// throws, of any type (CancellationError included), ends the watch, and
    /// this call rethrows it. `FilesystemBackend.watch` normalises cancellation.
    ///
    /// - Darwin:  DispatchSource kqueue. The first call follows source
    ///            registration.
    /// - Linux:   inotify-evented by default; the first call follows
    ///            `inotify_add_watch`. Automatic poll fallback when inotify
    ///            is unavailable.
    /// - Other:   200 ms poll; the first call follows the first snapshot.
    static func watchNewDirectory(
        at dir: URL,
        onChange: @escaping @Sendable () async throws -> Void
    ) async throws {
        // No drain here. Each platform watcher attaches first and makes its own
        // initial onChange call. A drain before the attach would leave a window
        // in which a job written between the drain and the attach raises no event.
        #if canImport(Darwin)
        try await watchKQueue(at: dir, onChange: onChange)
        #elseif os(Linux)
        try await watchLinux(at: dir, onChange: onChange)
        #else
        try await watchPoll(at: dir, onChange: onChange)
        #endif
    }
}
