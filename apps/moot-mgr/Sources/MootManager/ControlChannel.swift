// ControlChannel.swift
//
// The gated control channel for moot-mgr over a Unix domain socket.
//
// ============================ SECURITY BOUNDARY =============================
// This UDS is the preferred local channel for privileged state changes
// (MOOT_MGR_SPEC §15, Local control channel). The socket file is bound, then
// chmod'd to 0600 before listen() (owner-only read/write, set in
// POSIXSocket.listenUnix). A browser cannot speak a Unix domain socket.
// The permission bits are the access gate; no token is needed on the UDS.
// The same verbs are also served over loopback HTTP, behind the request gate
// and a bearer token (MOOT_MGR_SPEC §14, HTTP control plane).
//
// The protocol is line-oriented and tiny: a client connects, writes ONE control
// path optionally followed by a tab and a JSON body, terminated by a newline;
// the server applies the verb and writes back the JSON ControlResult. Verbs are
// the SAME control paths the HTTP control surface uses, dispatched through the
// shared HTTPReadAPI.applyControl so both surfaces have identical semantics.
//
//   request : "/api/control/monitoring/on\n"
//   request : "/api/control/retention\t{\"seconds\":3600}\n"
//   response: "{\"detail\":\"...\",\"ok\":true}\n"
// ===========================================================================
//
// Implementation: a POSIX Unix-domain listening socket (LoopbackHTTP.POSIXSocket)
// with no external packages. The POSIX path binds the socket path and chmods it
// to 0600 before listening, so the owner-only mode is set on the socket file
// itself. The accept loop runs on a dedicated thread; request reads run on GCD
// workers with a two-second deadline from the start of the read, bounding the
// client rather than server scheduling delay. Each read waits in poll() on the
// remaining deadline, not on SO_RCVTIMEO: Darwin refuses setsockopt(SO_RCVTIMEO)
// with EINVAL on a socket closed in both directions, even with a complete request
// still buffered. Verb dispatch stays on the actor.

import Dispatch
import Foundation
import MootProductIdentity
import OSLog
import LoopbackHTTP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

// MARK: - ControlChannel

/// The UDS-backed gated control channel. One instance per resident host.
public actor ControlChannel {

    /// Total request-read window from when the GCD worker begins reading. It bounds
    /// the client, not server scheduling delay. This is I/O timing, not engine
    /// computation; DispatchTime supplies a monotonic clock unaffected by wall-clock changes.
    nonisolated static let controlReadDeadline: DispatchTimeInterval = .seconds(2)

    /// The API whose `applyControl` implements the verbs (shared with the HTTP
    /// control surface so both behave identically).
    let api: HTTPReadAPI

    /// Filesystem path of the Unix domain socket.
    let socketPath: String

    let logger = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "MootManager.ControlChannel")

    var listenFD: Int32 = -1
    var acceptThread: Thread?
    /// One group per start, retained until its accept thread and every request finish.
    /// The accept thread enters before spawning each task, so actor enqueue order
    /// cannot leave an accepted request outside stop's accounting.
    var requestsInFlight: DispatchGroup?
    let running = RunningFlag()

    /// Test seam, nil in production. When installed, `serve` calls it on every exit
    /// path of each connection, after `close(fd)`. On a successful request, this
    /// observes completion of the reply write and close; failed reads also close
    /// and notify without a reply. Installed with `setServeCompletionHook(_:)`.
    var serveCompletionHook: (@Sendable () -> Void)?

    /// Test seam, nil in production. When installed, the accept thread calls it once per
    /// accepted descriptor, synchronously, right after `POSIXSocket.acceptOne` returns and
    /// before the descriptor is handed to `serve`. Its probe reads the running flag when
    /// called. The hook returns nothing, and the thread does not re-check running after it.
    /// While the channel is alive, the hook can pause the accept
    /// thread but cannot change whether the accepted connection is served. Installed with
    /// `setAcceptedConnectionHook(_:)` before `start()`.
    var acceptedConnectionHook: (@Sendable (@escaping @Sendable () -> Bool) -> Void)?

    // MARK: - Init

    /// Create the control channel.
    ///
    /// - Parameters:
    ///   - api:        The read-API whose `applyControl` implements the verbs.
    ///   - socketPath: Filesystem path for the UDS. Any existing file here is
    ///                 removed on `start()` so a stale socket cannot be reused.
    public init(api: HTTPReadAPI, socketPath: String) {
        self.api = api
        self.socketPath = socketPath
    }
}
