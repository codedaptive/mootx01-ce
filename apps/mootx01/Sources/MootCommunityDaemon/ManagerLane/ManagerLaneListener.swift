// ManagerLaneListener.swift
//
// The manager lane's loopback HTTP listener. It binds 127.0.0.1 on an OS-assigned
// port, publishes the port in `manager-lane.port`, and serves each connection once
// through a ManagerLaneRouter (ManagerLaneListener+Serve.swift). The accept loop runs on
// a dedicated thread, so its blocking poll() never occupies a cooperative-pool thread.
// Nothing here logs a request, a token or a body.

import Foundation
import LoopbackHTTP
import MootProductIdentity
import Synchronization
#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

public final class ManagerLaneListener: Sendable {
    /// The file, in the configuration directory, that holds the bound port as decimal
    /// digits and a newline.
    public static let portFileName = "manager-lane.port"
    /// The largest request body read; a longer one is answered 413.
    static let maxBodyBytes = 1024 * 1024
    /// How long one read of a connection may wait for bytes: 10 seconds, so a client
    /// that connects and sends nothing cannot hold a dispatch thread indefinitely.
    public static let receiveTimeoutSeconds = 10
    /// At most 16 connections are served at once; one accepted past that is answered
    /// 503 `busy` and closed unread.
    public static let maximumConnections = 16
    /// A request must arrive whole, headers and body, within 15 seconds of the accept,
    /// so a client trickling bytes under the read timeout still cannot hold a slot.
    public static let requestDeadlineSeconds = 15
    /// The write deadline each listener uses unless its init is given another: an admitted
    /// answer must be written whole within 15 seconds of the route producing it, so a client
    /// that stops reading cannot hold a slot.
    public static let responseWriteDeadlineSeconds = 15
    /// The busy answer's send may wait 1 second, so a client that does not read cannot
    /// stall the accept thread.
    static let busySendTimeoutSeconds = 1

    struct Running: Sendable {
        let port: UInt16
        let flags: ManagerLaneLoopFlags
        let wakeWriteFD: Int32
        let wakeReadFD: Int32
        let exit: DispatchSemaphore
    }

    let router: ManagerLaneRouter
    let portFileURL: URL
    private let running = Mutex<Running?>(nil)
    let admission = ManagerLaneAdmission(limit: maximumConnections)
    let writeDeadlineSeconds: Int

    public init(router: ManagerLaneRouter, portFileDirectory: URL,
                responseWriteDeadlineSeconds: Int = ManagerLaneListener.responseWriteDeadlineSeconds) {
        self.router = router
        writeDeadlineSeconds = responseWriteDeadlineSeconds
        portFileURL = portFileDirectory.appendingPathComponent(Self.portFileName)
    }

    /// Binds 127.0.0.1 on an OS-assigned port, writes the port file atomically, starts
    /// the accept loop and returns the port. While a loop is running, returns its port
    /// and starts nothing; a loop that ended because its listener failed is released
    /// and a new one is started. On a failure after the bind, the listener and wake
    /// pipe are closed before the error is thrown.
    public func start() throws -> UInt16 {
        try running.withLock { current in
            if let previous = current {
                guard previous.flags.listenerFailed.load(ordering: .acquiring) else { return previous.port }
                Self.release(previous)
                current = nil
            }
            let state = try launch()
            current = state
            return state.port
        }
    }

    /// Stops the accept loop and waits for it to close the listener, then removes the
    /// port file. Idempotent: a stop with nothing running only removes the port file.
    /// The whole stop runs under the `running` lock on a global-queue thread, so a
    /// concurrent start() waits and its port file is written after this one is removed.
    /// Neither the accept thread nor a connection takes the lock, so the wait for the
    /// accept thread cannot block on it.
    public func stop() async {
        await withCheckedContinuation { (continuation: CheckedContinuation<Void, Never>) in
            DispatchQueue.global(qos: .utility).async { [self] in
                running.withLock { current in
                    if let state = current {
                        state.flags.stopRaised.store(true, ordering: .releasing)
                        var byte: UInt8 = 1
                        _ = write(state.wakeWriteFD, &byte, 1)
                        Self.release(state)
                        current = nil
                    }
                    // A missing port file is the state stop() wants, so unlink's result
                    // is not checked.
                    unlink(portFileURL.path)
                }
                continuation.resume()
            }
        }
    }

    /// Waits for the accept thread to exit, then closes the wake pipe it polled.
    private static func release(_ state: Running) {
        state.exit.wait()
        close(state.wakeReadFD)
        close(state.wakeWriteFD)
    }
}
