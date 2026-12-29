// Watcher+KQueue.swift
//
// The Darwin directory watcher: a kqueue VNODE DispatchSource.

import Foundation

#if canImport(Darwin)
import Darwin
#elseif canImport(Glibc)
import Glibc
#endif

extension Watcher {
    // ── Darwin: kqueue via DispatchSource ────────────────────────────────────

    #if canImport(Darwin)
    /// Darwin directory watcher using a kqueue VNODE DispatchSource.
    /// Fires for write, extend, delete, and rename events on the directory fd.
    ///
    /// Calls `onChange` once after the source is registered, then once per
    /// kqueue event. Returns normally when the calling Task is cancelled: the
    /// stream's termination cancels the source, and the source's cancel handler
    /// closes the fd. Rethrows the first error `onChange` throws; the source is
    /// cancelled and the fd closed on that path too.
    static func watchKQueue(
        at dir: URL,
        onChange: @escaping @Sendable () async throws -> Void
    ) async throws {
        let fd = dir.path.withCString { open($0, O_EVTONLY) }
        guard fd >= 0 else {
            throw QueueError.watcherFailed(
                underlying: NSError(
                    domain: NSPOSIXErrorDomain,
                    code: Int(errno), userInfo: nil))
        }
        let source = DispatchSource.makeFileSystemObjectSource(
            fileDescriptor: fd,
            eventMask: [.write, .extend, .delete, .rename],
            queue: DispatchQueue.global(qos: .utility))

        // Registration and kqueue events both reach `onChange` through this
        // stream, which one loop below consumes. .bufferingNewest(1) holds at
        // most one pending call, so a burst of events during a call becomes one
        // later call, and calls never overlap.
        let (stream, continuation) = AsyncStream<Void>.makeStream(
            bufferingPolicy: .bufferingNewest(1))

        // The first onChange is yielded from the registration handler, not from
        // a drain issued after resume(). resume() installs the kevent
        // asynchronously, so a drain started right after it can run before the
        // kevent exists. A job written in that gap raises no kqueue event and is
        // missed until some later, unrelated, directory change. The registration
        // handler runs only once the kevent is installed, so the first call
        // happens after attach, and any write after it produces an event.
        source.setRegistrationHandler { continuation.yield(()) }
        source.setEventHandler { continuation.yield(()) }
        source.setCancelHandler {
            close(fd)
            continuation.finish()
        }
        // A Task cancelled while iterating, including before iteration starts,
        // ends the stream on its next next(), which runs this closure and
        // cancels the source.
        continuation.onTermination = { _ in source.cancel() }
        source.resume()
        // An error thrown by onChange leaves the loop without ending the stream,
        // so onTermination does not run on that path: the source handlers hold
        // the continuation, and the stream stays alive. This defer cancels the
        // source on every exit, and its cancel handler closes the fd. Cancelling
        // a source twice is a no-op, so the cancellation path is unaffected.
        defer { source.cancel() }

        // The loop does not wait for registration. If the watch is cancelled
        // before the source registers, the stream's `next()` sees the Task's
        // cancellation and ends the loop; the source's cancel handler also
        // finishes the stream, as a backstop.
        for await _ in stream {
            try await onChange()
        }
    }
    #endif
}
