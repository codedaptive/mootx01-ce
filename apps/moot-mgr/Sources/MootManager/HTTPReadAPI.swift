// HTTPReadAPI.swift
//
// The loopback HTTP read-API for moot-mgr. Serves the read-plane endpoints from the
// ObserverSink stats store, plus token-gated control and lane routes. Every request,
// whatever its method, passes one Host / Origin / body gate in serve(_:).
//
// ============================ SECURITY BOUNDARY =============================
// This is an MCP-adjacent endpoint. Read this block before changing any binding
// or auth check.
//
//  * LOOPBACK ONLY. The listening socket binds to 127.0.0.1 explicitly
//    (POSIXSocket.listenLoopbackTCP pins sin_addr to INADDR_LOOPBACK). We NEVER
//    bind INADDR_ANY / 0.0.0.0 (MOOT_MGR_SPEC §13, HTTP read plane).
//    Because the bind is loopback-only, off-host
//    peers cannot reach the port at all.
//
//  * EVERY REQUEST PASSES ONE GATE, BEFORE ROUTING. `serve(_:)` checks each
//    request, for every method, in this order:
//      1. Host: a present, non-loopback Host is rejected 421 (DNS-rebinding
//         guard, `isLoopbackHost`).
//      2. Origin: a present, non-loopback Origin is rejected 403 (CSRF guard,
//         `isOriginAllowed`; MOOT_MGR_SPEC §13, Request gate).
//      3. Body: a body shorter than its declared Content-Length is rejected 413.
//    Before the gate, a head LoopbackHTTP's read refuses (a non-token header
//    name among them, U+212A included, or an invalid or differing repeated
//    Content-Length) gets no response: the connection closes.
//    Absent Host and Origin, or empty after trimming SP and HTAB, are allowed
//    (curl, native clients). Routing and the SSE upgrade run only once the gate
//    admits the request.
//
//  * READ ENDPOINTS ARE UNAUTHENTICATED BUT GATED. GET /api/server, /api/estates,
//    /api/topology/estates, /api/events (JSON, or the SSE tail) and /api/config return
//    metadata only (counts, enums, ISO-8601 timestamps). No memory/rung content ever crosses these ungated endpoints; see
//    MOOT_MGR_SPEC §13, HTTP read plane. The request gate applies to them too.
//    GET /api/lane (the exact path) is one of them: metadata only (a state, a
//    refusal code from a fixed list, a retry delay, a timestamp), served from the
//    keep-alive's cached last check. It never calls the manager lane, so an
//    unauthenticated read sends nothing to the daemon.
//
//  * THE FEATURE ROUTES UNDER /api/lane/ ARE TOKEN-GATED. Every request under the
//    `/api/lane/` prefix (HTTPReadAPI+LaneRoutes.swift), GET and POST alike, needs
//    the control surface's Bearer token, checked after the request gate; without
//    it the answer is 401 and no lane call is made. Each route then makes one
//    manager-lane call and answers with the fields it names only. Under the prefix:
//    GET /hosted-estates calls `mootx01/host/hosted-estates`; GET /recall?q=
//    (moot_memory_search), /contradictions (moot_lens_contradiction), /facts
//    (moot_fact_search), /proposals (moot_connection_proposals), POST /facts/review
//    (moot_review_fact) and /proposals/review (moot_review_tunnel) each send one
//    `tools/call`. The six estate routes (HTTPReadAPI+EstateRoutes.swift) and the
//    six review routes (HTTPReadAPI+ReviewRoutes.swift) each send one `tools/call`
//    of a Community tool with no provider tuple: GET /estate, POST /estate/create,
//    /open, /migrate, /recover, /cancel (moot_community_estate_*); GET /review,
//    /review/session?kind=, POST /review/apply, /reverse, /resolve-duplicate and
//    /complete (moot_community_review_*). The eleven POSTs change state on the
//    daemon; recover accepts only a choice id the daemon offered, and the four
//    review POSTs only ids the latest session read offered. The first-party and
//    review routes return record text (item subject and detail, action effects);
//    the estate routes lifecycle state. A bad query or body is 400 with no lane
//    call; a tool refusal answers its code only. Distinct from GET /api/lane above.
//    The three service routes (HTTPReadAPI+ServiceRoutes.swift) are the exception
//    to the one lane call: GET /service, POST /service/start and /service/stop
//    call launchctl on the daemon's own launchd job through `daemonService`
//    (DaemonServiceManager), never the daemon, and answer moot-mgr's own codes;
//    nothing launchctl prints reaches a reply.
//
//  * CONTROL OVER HTTP IS TOKEN-GATED. POST /api/control/* (monitoring on/off,
//    set retention, set topology default view) additionally requires a Bearer token (Authorization: Bearer
//    <token>), compared in constant time against the app-injected token. A
//    missing or short token is rejected 401. The request gate runs first, so a
//    cross-origin Origin is refused 403 before any token is examined.
//    Control is NEVER exposed over plain unauthenticated HTTP. The preferred
//    privileged path is the Unix domain socket (ControlChannel.swift); this
//    HTTP control surface requires the configured bearer token
//    (MOOT_MGR_SPEC §14, HTTP control plane).
//
//  * THE MANAGER LANE ROUTES ARE CONTROL VERBS. POST /api/control/lane/setup
//    {"code","password"}, /api/control/lane/connect {"password"} and
//    /api/control/lane/status pass the same gate and token, then reach the
//    daemon's manager lane through ManagerLaneClient (S-522, S-527). moot-mgr
//    holds the derived keys and the current verified session token in memory
//    only, never the password (S-573); the lane paths log nothing, and no
//    reply echoes the request body or the token.
//
//  * THE AUTOMATIC LANE CHECK IS MOOT-MGR'S OWN CALL. Every 5 s, on its own
//    timer (ManagerLaneKeepAlive), moot-mgr runs the same lane status through
//    the same ManagerLaneClient (S-555): a ping with the held token, and an
//    exchange only when it has none or the ping answers `token_invalid`
//    (S-573). It is not a request: it does not pass
//    the HTTP gate and needs no control token, so the page stores none between
//    checks: it reads the typed token only when the user runs a verb or a
//    feature route. Each lane verb's outcome replaces the cached status the read
//    serves.
// ===========================================================================
//
// Implementation: the listening + per-connection I/O run on a dedicated
// background Thread using POSIX sockets (LoopbackHTTP.POSIXSocket). The bind
// address is set explicitly to 127.0.0.1, so the loopback-only boundary is
// enforced by the bind call itself.
// Each request that needs the store hops onto the MootManager actor via an
// async Task; the socket fd stays owned by the connection handler.
//
// Over 150 lines: the SECURITY BOUNDARY block above, the actor's stored state and its
// init stay together in this file; its methods are in the HTTPReadAPI+*.swift extensions.

import Foundation
import MootProductIdentity
import OSLog
import LoopbackHTTP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

// MARK: - HTTPReadAPI

/// The loopback HTTP server exposing the moot-mgr read-API and the gated HTTP
/// control surface. One instance per resident host.
public actor HTTPReadAPI {

    // MARK: - Configuration

    /// The manager the API reads from and dispatches control verbs to.
    let manager: MootManager

    /// The admin engine that provisions estates and runs quiesce/drain. Optional:
    /// a host configured without an admin plane (the pure-observer host) leaves
    /// this nil, and the admin verbs then report "admin plane not available" rather
    /// than 404 — the gate still applies, there is simply nothing to drive. When
    /// present, the admin verbs in `applyControl` route to it. Reached ONLY after
    /// the gate (see the SECURITY BOUNDARY block) — admin is a privileged write.
    let admin: EstateAdmin?

    /// The TCP port requested on 127.0.0.1 (0 = OS-assigned).
    let requestedPort: UInt16

    /// The bearer token required for POST /api/control/* over HTTP. Compared in
    /// constant time. A control request without a matching token is rejected.
    let controlToken: String

    /// Process start instant, used to compute uptime for /api/server. Injected
    /// so tests are deterministic.
    let startInstant: Date

    /// The API's clock: stamps snapshots and supplies the admin provision instant.
    /// Injected for determinism in tests.
    let clock: @Sendable () -> Date

    /// Test seam, nil in production. `applyControl` awaits this hook with the verb
    /// path after it is entered and before the verb takes effect, so a test can hold
    /// one verb inside the real dispatch on either surface. The hook runs on this
    /// actor; while it suspends, other actor calls may interleave (actor reentrancy).
    /// Installed with `setControlDispatchEntryHook(_:)`.
    var controlDispatchEntryHook: (@Sendable (String) async -> Void)?

    /// The daemon's manager-lane client behind the `lane/*` verbs, the gated
    /// `/api/lane/` feature routes and the keep-alive.
    let laneClient: ManagerLaneClient

    /// The automatic 5-second lane check on `laneClient`, and the cached status
    /// `GET /api/lane` serves. Started by the resident host, stopped by `stop()`.
    let laneKeepAlive: ManagerLaneKeepAlive

    /// The recovery choices and migration plan the latest estate lifecycle state
    /// offered. `POST /api/lane/estate/recover` and `.../migrate` accept only
    /// these and start empty, so there is no default; an estate write clears
    /// them before its call, and a read records only when no write overlapped
    /// it (`EstateOffers.readToken`, `finishingWrite(_:startedAt:)`).
    var estateOffers = EstateOffers()

    let logger = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "MootManager.HTTPReadAPI")

    /// Bounded concurrency gate: limits simultaneous in-flight connections to
    /// `MootMgrMaxLoopbackConnections` (default 16, overrideable via env var).
    /// Connections beyond the cap are shed with HTTP 503 + Retry-After before
    /// any request parsing runs.
    let connGate: MootMgrConnGate

    /// Count of SSE streams currently open on this server. Actor-isolated: only
    /// `streamEvents` increments/decrements this counter. The cap (8) prevents a
    /// single observer from holding all `connGate` slots with long-lived SSE
    /// streams, starving POST /api/control/* requests. 8 is generous for a local
    /// dashboard (typically 1-2 tabs). The cap is separate from `connGate` so a
    /// burst of normal API requests is not affected when the SSE cap is full.
    var activeSSECount: Int = 0
    /// Maximum concurrent SSE streams. 8 covers realistic local dashboard use
    /// (multiple browser tabs) while preventing unbounded slot consumption.
    let maxSSEConnections: Int = 8

    /// The listening socket fd; -1 when not running.
    var listenFD: Int32 = -1
    /// The actual bound port (resolved when requestedPort was 0).
    var actualPort: UInt16 = 0
    /// The accept-loop thread.
    var acceptThread: Thread?
    /// Set false to stop the accept loop.
    let running = RunningFlag()

    // MARK: - Init

    /// Create the read-API server.
    ///
    /// - Parameters:
    ///   - manager:      The started `MootManager` to read from.
    ///   - port:         TCP port to bind on 127.0.0.1 (0 = OS-assigned).
    ///   - controlToken: Bearer token gating the HTTP control surface. A token
    ///                   shorter than 16 chars disables the control surface
    ///                   (treated as "no credential" — see `isAuthorized`).
    ///   - startInstant: The host start time (for uptime).
    ///   - clock:        Injected clock for snapshot timestamps and the admin
    ///                   provision instant.
    ///   - admin:         The admin engine for estate provisioning/lifecycle. nil
    ///                    for a read-only/observer host (admin verbs then report
    ///                    "not available").
    ///   - laneClient:    The manager-lane client. nil uses the production client
    ///                    (the published lane port, URLSession, PBKDF2).
    ///   - daemonService: The daemon's launchd job behind the service routes. nil
    ///                    uses the production manager (/bin/launchctl, this user's
    ///                    daemon job); constructing it runs nothing.
    public init(
        manager: MootManager,
        port: UInt16,
        controlToken: String,
        startInstant: Date,
        clock: @escaping @Sendable () -> Date = { Date() },
        admin: EstateAdmin? = nil,
        maxConnections: Int? = nil,
        laneClient: ManagerLaneClient? = nil,
        daemonService: DaemonServiceManager? = nil
    ) {
        self.manager = manager
        let client = laneClient ?? ManagerLaneClient()
        self.laneClient = client
        self.daemonService = daemonService ?? DaemonServiceManager()
        self.laneKeepAlive = ManagerLaneKeepAlive(check: { [client] in await client.check() })
        self.requestedPort = port
        self.controlToken = controlToken
        self.startInstant = startInstant
        self.clock = clock
        self.admin = admin
        // Use the explicit override when provided (tests); otherwise read the env
        // var / default inside MootMgrConnGate.init.
        if let cap = maxConnections {
            self.connGate = MootMgrConnGate(maxConcurrent: max(1, cap))
        } else {
            self.connGate = MootMgrConnGate()
        }
    }

    /// The ids the latest review session read offered, per review kind: the only
    /// ids the review POST routes accept. An accepted write drops every offer at
    /// `beginWrite`, and a read records only if no write overlapped it (`readStart`).
    let reviewOffers = ReviewOfferBook()

    /// The plan, scope and job ids the latest transfer reads and writes offered:
    /// the only ids the transfer routes accept. An accepted execute or cancel drops
    /// every offer at `beginWrite`, and a read records only if no write
    /// overlapped it (`readStart`).
    let transferOffers = TransferOffers()

    /// The daemon's launchd job behind `/api/lane/service`: its state read, and
    /// the start and stop that share one in-flight slot.
    let daemonService: DaemonServiceManager
}
