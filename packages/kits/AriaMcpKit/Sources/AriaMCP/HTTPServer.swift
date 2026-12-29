// HTTPServer.swift

import Foundation
import GeniusLocusKit
import ServingLib

/// The ARIA_MCP loopback HTTP transport (MCP "Streamable HTTP").
///
/// This transport drives the existing, transport-neutral `ARIA_MCPDispatcher`
/// unchanged; the dispatcher does not know or care which transport invoked it.
/// stdio remains the default transport (testing, migrations); the resident HTTP
/// server is selected by `AriaMCPMain` when `MOOTX01_HTTP_PORT` is set.
///
/// SECURITY: the listener binds loopback only (`POSIXSocket.listenLoopbackTCP`
/// hard-pins `INADDR_LOOPBACK`). There is no authentication on the
/// Community-Edition transport, but `route` enforces a
/// CSRF/DNS-rebinding guard: a request whose `Origin` is present and non-loopback
/// is rejected (403) before dispatch.
/// The Enterprise OAuth layer composes ABOVE this transport in v2, never inside it.
///
/// SECURITY: endpoint ownership. The first-party lane at `/mcp/first-party`
/// authenticates it: the client verifies a descriptor MAC before dialing and
/// completes a mutual HKDF handshake, so a port squatter cannot impersonate the
/// daemon to a first-party caller. The third-party lane does not: the client
/// configs the installer writes point at a fixed `http://127.0.0.1:4242`, so a
/// same-user local process that binds the port before the daemon could
/// impersonate it to MCP clients. That is accepted for CE because (1) the
/// daemon holds the port continuously through launchd `RunAtLoad` +
/// `KeepAlive`; (2) the listener sets `SO_REUSEADDR` only, not `SO_REUSEPORT`,
/// so the port cannot be taken while the daemon listens; (3) an attacker who
/// can kill the daemon and win the rebind already runs as the user and can read
/// the estate files directly. Closing it needs the client to verify the server,
/// which third-party MCP clients do not do; a client-to-server token would be
/// handed to whoever holds the port. Moving HTTP clients to stdio is not a fix:
/// the HTTP transport exists so clients share one resident daemon.
///
/// HARDENING: bounded concurrency via `globalConcurrencyGate` (default 64
/// concurrent / 256 queued). The accept loop uses a two-phase gate protocol:
/// `tryEnqueue()` (non-blocking depth check, runs on the accept thread) is
/// called immediately after `accept()`; overflow connections are shed inline
/// with HTTP 503 + Retry-After:1 without ever parking the accept thread.
/// `waitForSlot()` (async suspension that enforces maxConcurrent) runs inside
/// the spawned Task, freeing the cooperative-executor thread while the Task
/// waits; this prevents the deadlock where blocking waiters starve off-pool
/// read continuations. Per-request latency
/// is tracked in fast/mid/slow buckets and 4xx/5xx/shed counts are exposed
/// as module-level atomics, picked up by `ServerMetricsTelemetry`.
///
/// SSE isolation: SSE streams (`GET /api/events`) use a SEPARATE
/// `globalSSEConcurrencyGate` (default 16 concurrent, maxQueued=0). A normal
/// gate slot is acquired at accept time for request parsing then released
/// immediately before the SSE stream starts; the SSE gate slot is then
/// acquired and held for the full stream lifetime. This prevents idle SSE
/// clients from exhausting the 64-slot normal pool and blocking all
/// POST/JSON-RPC traffic.
public struct HTTPServer: Sendable {

    public let dispatcher: ARIA_MCPDispatcher
    /// TCP port on 127.0.0.1 (0 = OS-assigned, used by tests).
    public let port: UInt16
    /// Maximum request body. MCP `tools/call` argument bodies can exceed
    /// LoopbackHTTP's 64 KiB default, which would silently truncate — so the
    /// transport sets a large cap. Default
    /// 4 MiB; `AriaMCPMain` overrides from `MOOTX01_HTTP_MAX_BODY_BYTES`.
    public let maxBodyBytes: Int
    /// Returns the latest topology snapshot payload for the given estate ID string,
    /// or nil if no snapshot has been written yet. Injected at init by AriaResident
    /// so the HTTP transport never imports ObserverSink. When nil, GET /api/graph
    /// returns structurePending:true (no snapshot in store).
    public let topologyReader: (@Sendable (String?) async -> Data?)?
    /// Concurrency gate for normal request/response cycles — injectable for testing
    /// (default: process-wide `globalConcurrencyGate`).
    public let concurrencyGate: ConcurrencyGate
    /// Concurrency gate for long-lived SSE streams — separate from the normal gate
    /// so SSE connections cannot starve POST / JSON-RPC traffic. Injectable for
    /// testing (default: process-wide `globalSSEConcurrencyGate`).
    public let sseConcurrencyGate: ConcurrencyGate
    /// The first-party authenticated lane, or `nil`.
    ///
    /// `nil` makes the ENTIRE `/mcp/first-party` subtree unavailable: no
    /// handshake route, no request route, and no capability advertisement. A
    /// construction that serves the lane passes one; every other construction
    /// leaves it `nil`, so the lane is dark by construction rather than by a
    /// runtime flag someone remembered to leave off.
    public let firstPartyAuth: FirstPartyAuthServer?
    public let applicationService: (any FirstPartyApplicationService)?
    /// The estate hosts this serve runs, one status per host. `GET /api/admin/estates`
    /// and the first-party `mootx01/host/hosted-estates` method report each rostered
    /// estate's duty state from here. Empty when the transport runs without a host
    /// roster (stdio, tests, community mode), and then every listed estate reports
    /// `unhosted`.
    public let estateHosts: [EstateHostStatus]
    /// The GeniusLocusKit that holds the rostered estates. The first-party
    /// hosted-estates method reads each estate's backend and mount state through
    /// it when the dispatcher has no tooling. `nil` leaves that method answering a
    /// sealed internal error in that case.
    public let estateKit: GeniusLocusKit?
    /// The daemon's seam that opens a manager setup window, or `nil`. With `nil`
    /// `mootx01/manager/open-setup-window` with an `id` falls to the application
    /// service, then to the dispatcher's method-not-found; the plain lane always answers that.
    public let managerSetupWindowOpener: (any ManagerSetupWindowOpener)?
    /// Hooks the accept loops of `run()` and `serve(withFD:)` call; tests set it
    /// to hold the accept thread between iterations. `nil` runs no hooks.
    var acceptLoopProbe: AcceptLoopProbe? = nil

    public init(
        dispatcher: ARIA_MCPDispatcher,
        port: UInt16 = 4242,
        maxBodyBytes: Int = 4 * 1024 * 1024,
        topologyReader: (@Sendable (String?) async -> Data?)? = nil,
        concurrencyGate: ConcurrencyGate = globalConcurrencyGate,
        sseConcurrencyGate: ConcurrencyGate = globalSSEConcurrencyGate,
        firstPartyAuth: FirstPartyAuthServer? = nil,
        applicationService: (any FirstPartyApplicationService)? = nil,
        estateHosts: [EstateHostStatus] = [],
        estateKit: GeniusLocusKit? = nil,
        managerSetupWindowOpener: (any ManagerSetupWindowOpener)? = nil
    ) {
        self.dispatcher = dispatcher
        self.port = port
        self.maxBodyBytes = maxBodyBytes
        self.topologyReader = topologyReader
        self.concurrencyGate = concurrencyGate
        self.sseConcurrencyGate = sseConcurrencyGate
        self.firstPartyAuth = firstPartyAuth
        self.applicationService = applicationService
        self.estateHosts = estateHosts
        self.estateKit = estateKit
        self.managerSetupWindowOpener = managerSetupWindowOpener
    }
}
