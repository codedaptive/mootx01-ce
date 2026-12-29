// MootManager.swift
//
// The manager core: store ownership, the global monitoring on/off switch, the
// retention window/loop, and the read/status surface. A PURE OBSERVER — it
// never hosts an estate DB.
//
// Responsibilities:
//   1. Provision/own the ObserverSink StatsStore (SQLite) at a configurable
//      path.
//   2. Own the global on/off switch — setMonitoring(_:) writes the control
//      flag row. This IS the broadcast: consumers' sinks read the flag.
//   3. Run a retention pass — runRetention(now:) computes cutoff = now - window
//      (the app may read the clock here; determinism applies to engines/libs,
//      not the app's own loop) and rolls off old rows via StatsStore's
//      caller-supplied-cutoff retention engine.
//   4. Expose a read/status surface — status(now:recentEventLimit:) summarises
//      samples grouped BY DROPBOX and BY ESTATE, recent events, and the store's
//      own DB-layer health.
//
// Registration is implicit: consumers emit with a dropbox_id, and the manager
// reads and groups by it. No registrations/heartbeat table exists.
//
// Threading: MootManager is an actor — the manager process is single-instance,
// and actor isolation gives a clean Sendable boundary around the open store.

import Foundation
import MootProductIdentity
import OSLog
import ObserverSink
import PersistenceKit
import AriaLexiconLib
import CognitionKit
import LatticeLib

// MARK: - MootManager

/// The MOOTx01 observer/manager. Owns the central stats store, the global
/// monitoring switch, and the retention window.
///
/// ## Lifecycle
///
/// ```swift
/// let manager = MootManager(config: .fromEnvironment())
/// try await manager.start()
/// try await manager.setMonitoring(true)
/// let report = try await manager.status(now: Date())
/// _ = try await manager.runRetention(now: Date())
/// await manager.stop()
/// ```
public actor MootManager {

    // MARK: - State

    /// The resolved configuration (store path + retention window/cadence).
    public let config: ManagerConfig

    /// The owned stats store. Non-nil after `start()` succeeds.
    var store: StatsStore?

    /// Actor-isolated payload facts; only tests substitute the bundled taxonomy.
    var fdc: any FDCFacts = LatticeFDC()

    /// Runtime override of the retention window, set via the gated control
    /// channel (`set retention`). `nil` means "use `config.retentionWindow`".
    ///
    /// Persisted to the prefs sidecar (`ManagerPrefs`, `<store-stem>-prefs.json`, `stats-prefs.json` by
    /// default) next to the stats store so the override survives process restart. Loaded in `start()`
    /// and written in `setRetention(window:)`. The manager owns that directory,
    /// so it owns the sidecar file.
    var retentionOverride: TimeInterval?

    /// The topology view the dashboard opens by default, served on `/api/config`.
    /// Restored from the prefs sidecar in `start()` (an unknown or absent stored id
    /// gives `TopologyDefaultView.fallback`) and set by `setTopologyDefaultView(_:)`.
    public internal(set) var topologyDefaultView: String = TopologyDefaultView.fallback

    /// The cutoff the most-recent `runRetention(now:)` pass used, surfaced by
    /// `/api/config` so the dashboard can show when data was last rolled off.
    ///
    /// Tracked on the actor rather than read back from the store's `retention_cutoff`
    /// control row because `StatsStore` has no public reader for that row — the
    /// control row exists as a durable audit record for the governor, not as a
    /// runtime read-back surface. The host runs the retention loop in-process so
    /// the actor is the authoritative owner of "what cutoff did we last apply."
    /// Holds the epoch-zero sentinel until the first pass runs (matching the
    /// store's own seed value, so the API reports the same "never" before the
    /// first roll-off).
    var lastRetentionCutoff: Date = Date(timeIntervalSince1970: 0)

    /// Single-slot cache of the decoded + FDC-enriched topology snapshot,
    /// keyed by (estate filter, raw snapshot bytes). The governor rewrites
    /// the snapshot only when estate content changes; the dashboard polls
    /// far more often — a hit skips the ~1MB JSONDecoder pass and every
    /// FDC label lookup (see readTopologySnapshot). Cached `nodes` retain their
    /// decoded `udcCode` field, like `createdTs`/`tombstonedTs`: the
    /// `codes`/`codeIndex` dictionary is rebuilt from these cached nodes
    /// on every call by `GraphPayload.init`, so a cache hit and a cache miss
    /// always produce byte-identical `codes`/`codeIndex` output. Only
    /// `readTopologySnapshot` reads it; the v4 levels (`topologyLevel`) decode the
    /// snapshot bytes with their own light types.
    var topologyEnrichmentCache: (
        estateKey: String?, raw: Data,
        nodes: [GraphNodePayload], edges: [GraphEdgePayload],
        communities: [GraphCommunityPayload]?, folds: [GraphFoldPayload],
        bridges: [GraphBridgePayload],
        topologyVersion: Int,
        coordinateFrameVersion: Int, generatedTs: String?
    )? = nil

    let logger = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "MootManager")

    /// DoS bound for the unauthenticated loopback read APIs. The dropbox-ID
    /// set derived from the event stream is attacker-influenceable (a poisoned
    /// local stats store can mint many unique dropbox IDs), and each ID drives
    /// a separate per-dropbox metric query (8×N on /api/estates, N on
    /// /api/graph). 200 is far above any real installation (1–10 dropboxes)
    /// while bounding worst-case fan-out.
    static let maxDropboxIDsPerQuery = 200

    /// Per-dropbox row cap for the viz-metric historical scan. A single
    /// dropbox can retain many samples within the retention window; the graph
    /// path dedups to latest-per-(estate,signal), so the newest N rows suffice.
    static let maxMetricRowsPerDropbox = 2000

    // MARK: - ARIA_MCP proxy

    /// Base URL for ARIA_MCP read endpoints, resolved once per manager at init.
    let daemonBase: String

    // MARK: - Initialisation

    /// Create a manager with the given configuration. Call `start()` before
    /// any other method to provision and open the store.
    ///
    /// - Parameters:
    ///   - config: The resolved configuration.
    ///   - daemonBase: Optional ARIA_MCP base URL. When nil, reads `ARIA_MCP_API_BASE`
    ///     once at init, falling back to `http://127.0.0.1:4242`.
    public init(config: ManagerConfig, daemonBase: String? = nil) {
        self.config = config
        self.daemonBase = daemonBase
            ?? ProcessInfo.processInfo.environment["ARIA_MCP_API_BASE"]
            ?? "http://127.0.0.1:4242"
    }
}
