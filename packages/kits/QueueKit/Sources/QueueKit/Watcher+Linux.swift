// Watcher+Linux.swift
//
// The Linux directory watcher: inotify, falling back to the poll watcher.

import Foundation

#if canImport(Darwin)
import Darwin
#elseif canImport(Glibc)
import Glibc
#endif

extension Watcher {
    // ── Linux: inotify-evented with poll fallback ────────────────────────────

    #if os(Linux)
    /// Linux directory watcher.
    ///
    /// Attempts inotify-evented watching (sub-millisecond latency on IN_MOVED_TO
    /// and IN_CREATE events, which cover the atomic tmp→new job rename). If
    /// inotify is unavailable (kernel watch-limit exhausted, filesystem that
    /// doesn't support inotify, etc.) falls back to 200 ms polling automatically
    /// — the same guarantee, at coarser granularity. Returns normally when the
    /// task is cancelled, on either path.
    static func watchLinux(
        at dir: URL,
        onChange: @escaping @Sendable () async throws -> Void
    ) async throws {
        let ifd = openInotify(at: dir)
        if ifd >= 0 {
            // Evented path: inotify is available. Defer close so it is always
            // released, whether the watch returns normally or rethrows an error
            // from the poll loop or from onChange.
            defer { Glibc.close(ifd) }
            // The watch is attached once inotify_add_watch has succeeded. This
            // first call follows the attach, so a job written before it is seen
            // by this call, and a job written after it raises an event for the loop.
            try await onChange()
            try await runInotifyLoop(fd: ifd, onChange: onChange)
        } else {
            // Inotify unavailable — fall back to 200 ms poll. The poll path is
            // shared with non-Darwin non-Linux platforms (where it is the sole
            // watcher). Always correct; the inotify-evented path is lower latency,
            // not a correctness requirement. watchPoll makes its own first call,
            // so this branch does not call onChange itself.
            try await watchPoll(at: dir, onChange: onChange)
        }
    }

    /// Attempts to set up an inotify instance watching `dir` for new-file events.
    ///
    /// Returns the ready inotify fd on success, or -1 when inotify is unavailable
    /// (e.g. `EMFILE` / `ENOMEM` / kernel watch-limit exhausted, or a filesystem
    /// that doesn't support inotify such as NFS or certain FUSE mounts).
    ///
    /// Caller must call `Glibc.close(fd)` on the returned fd when it is >= 0.
    ///
    /// Events watched:
    ///   IN_MOVED_TO   — the atomic tmp→new rename that QueueKit uses for
    ///                   O_EXCL job enqueue (the primary event).
    ///   IN_CREATE     — direct file creation (belt-and-suspenders).
    private static func openInotify(at dir: URL) -> Int32 {
        // IN_CLOEXEC prevents fd leakage across exec(). Matches O_CLOEXEC
        // semantics; the kernel constant is defined as O_CLOEXEC in <sys/inotify.h>.
        let ifd = inotify_init1(IN_CLOEXEC)
        guard ifd >= 0 else { return -1 }

        // IN_MOVED_TO catches the atomic tmp→new rename (the primary QueueKit
        // enqueue path). IN_CREATE catches any direct creation as a fallback.
        let mask: UInt32 = IN_CREATE | IN_MOVED_TO
        let wd = dir.path.withCString { inotify_add_watch(ifd, $0, mask) }
        if wd < 0 {
            // add_watch can fail when the per-process or system-wide inotify
            // watch limit is exhausted (ENOSPC / ENOMEM), or on filesystems
            // that don't support inotify. Signal fallback to the caller.
            Glibc.close(ifd)
            return -1
        }
        return ifd
    }

    /// Event loop for an already-initialized inotify fd.
    ///
    /// Uses `poll(2)` with a 500 ms timeout so Task cancellation is detected
    /// within half a second between event batches — inotify fd reads would
    /// otherwise block indefinitely. Each non-empty read drains the kernel event
    /// buffer and triggers one `onChange` call. The onChange handler calls
    /// `drainAvailable(limit:)` upstream, which is the authority on what is
    /// claimable; the inotify event is a wake hint only (spurious wakes are
    /// harmless). Returns normally once the task is cancelled. Rethrows the
    /// first error `onChange` throws; the caller's defer closes the fd.
    private static func runInotifyLoop(
        fd ifd: Int32,
        onChange: @escaping @Sendable () async throws -> Void
    ) async throws {
        // 4096-byte buffer fits dozens of `inotify_event` structs per read.
        // We don't parse the events — we just need to drain the fd so it
        // doesn't accumulate unread events between wakes.
        let bufSize: Int = 4096
        let buf = UnsafeMutableRawPointer.allocate(byteCount: bufSize, alignment: 8)
        defer { buf.deallocate() }

        while !Task.isCancelled {
            // poll() with 500 ms timeout — wakes on inotify events or on
            // timeout. The timeout keeps the Task.isCancelled check responsive
            // without introducing a busy-wait spin.
            var pfd = pollfd(fd: ifd, events: Int16(POLLIN), revents: 0)
            // Explicit nfds_t cast: a bare integer literal is ambiguous as
            // poll()'s second argument under the Glibc bindings.
            let ret = Glibc.poll(&pfd, nfds_t(1), 500)
            if ret < 0 {
                let err = errno
                if err == EINTR { continue }  // interrupted by signal — retry
                throw QueueError.watcherFailed(
                    underlying: NSError(
                        domain: NSPOSIXErrorDomain,
                        code: Int(err), userInfo: nil))
            }
            guard ret > 0 else { continue }  // timeout — loop to check cancellation

            // Read and discard the inotify event structs to drain the kernel
            // buffer. Multiple renames may batch into one read; a single
            // onChange covers the whole batch since drainAvailable(limit:) scans new/.
            let n = Glibc.read(ifd, buf, bufSize)
            if n > 0 {
                try await onChange()
            }
        }
    }
    #endif  // os(Linux)
}
