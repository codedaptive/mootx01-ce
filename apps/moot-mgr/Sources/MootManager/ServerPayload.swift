// ServerPayload.swift
//
// Codable payload struct for the moot-mgr loopback HTTP read-API.
//
// This shape is the read-plane route payload (MOOT_MGR_SPEC §13, Routes;
// MOOT_MGR_INTERFACE §6, HTTP read routes), consumed by the web dashboard.
// Only fields with a source are populated; metrics absent from the stats store
// (for example rung completeness, HLC drift) are OMITTED rather than faked.
// A faked metric in a read API is worse than an absent one.
//
// CONTENT-SAFETY INVARIANT (MOOT_MGR_SPEC §13, HTTP read plane):
// every field here is metadata only: counts, enums, ISO-8601
// timestamps, booleans, identifiers. No rung/memory content is ever projected onto a
// read payload. If a future field would carry recalled content, it does NOT belong in this file.
//
// Timestamps are emitted as ISO-8601 UTC TEXT (matching the store's on-disk
// format) so the wire format is stable and human-readable, never epoch floats.

import Foundation

// MARK: - ServerPayload (GET /api/server)

/// Server / process / monitoring-state summary (MOOT_MGR SPEC §13, /api/server).
///
/// Estate-agnostic. Sources what the resident host knows about itself and the
/// stats store: process uptime, the global monitoring flag, the count of distinct
/// estates seen in the event samples, total sample volume, and live process
/// metrics (RSS, CPU, RPC count, connections, protocol version, and kernel
/// backend) read from the latest server.* and substrate.kernel.backend_selected
/// samples. All server-metric fields are optional and nil when no matching
/// sample exists; the dashboard renders nil fields as absent values.
///
/// Derived rates (rpcRate, cpuPct) are computed from the delta between the two
/// most-recent stored samples of server.rpc_count and server.cpu_user_ms. They
/// are nil when fewer than two samples exist (cold start or monitoring just toggled on).
///
/// byDropbox lists every observer dropbox seen in the store with its sample counts,
/// powering the Connects tab and the Overview "Top Observers" panel.
///
/// capabilities lists the shipped NeuronKit capability names from CognitionKit's
/// compile-time shippedNeuronKitCapabilities constant.
public struct ServerPayload: Codable, Sendable, Equatable {
    /// Whether the global monitoring flow-down switch is ON.
    public let monitoringEnabled: Bool
    /// Whole seconds the resident host has been running (host-supplied; the
    /// caller owns the clock).
    public let uptimeSeconds: Int
    /// Number of distinct estates observed in the event samples.
    public let estateCount: Int
    /// Total metric samples currently retained in the store.
    public let totalMetrics: Int
    /// Total event samples currently retained in the store.
    public let totalEvents: Int
    /// Logical size of the stats store file in bytes (DB-layer health).
    public let storeSizeBytes: Int64
    /// Total page count of the stats store SQLite file. nil when the backend
    /// does not report page-level stats (e.g. InMemory).
    public let storePageCount: Int?
    /// Free-list page count — pages allocated but unused. Non-zero indicates
    /// fragmentation; a VACUUM would reclaim these. nil when unavailable.
    public let storeFreelistPageCount: Int?
    /// WAL frame count — frames written but not yet checkpointed back to the
    /// main database file. High counts indicate infrequent checkpointing. nil
    /// when the backend is not in WAL mode or stats are unavailable.
    public let storeWalFrameCount: Int?
    /// SQLite page-cache hit ratio in [0, 1]. Values close to 1.0 mean most
    /// reads are served from memory; values below ~0.8 suggest cache pressure.
    /// nil when the backend does not report cache stats.
    public let storeCacheHitRatio: Double?
    /// Cumulative transaction commit count since the store was opened. nil when
    /// the backend does not report transaction counters.
    public let storeTransactionCommitCount: Int64?
    /// Total data rows across all tables in the stats store. nil when the
    /// backend does not report row counts.
    public let storeRowCount: Int?
    /// Process RSS in megabytes. nil when no server.rss_mb sample exists.
    public let rssMb: Double?
    /// User-mode CPU time in milliseconds since process start. nil when no server.cpu_user_ms sample exists.
    public let cpuUserMs: Double?
    /// Total RPC calls since process start. nil when no server.rpc_count sample exists.
    public let rpcCount: Int?
    /// Active HTTP connection count. nil when no server.connections sample exists.
    public let connections: Int?
    /// MCP protocol version string, from the "version" tag on server.proto_version. nil when absent.
    public let protoVersion: String?
    /// Kernel backend kind string (e.g. "simd", "scalar"), from the "backend" tag on
    /// substrate.kernel.backend_selected. nil when absent.
    public let kernelBackend: String?
    /// RPC calls per second, derived from the delta of the two most-recent
    /// server.rpc_count samples. nil when fewer than two samples exist.
    public let rpcRate: Double?
    /// Approximate user-mode CPU percentage, derived from the delta of the two
    /// most-recent server.cpu_user_ms samples divided by wall-clock delta × 100.
    /// nil when fewer than two samples exist or the sample interval is zero.
    public let cpuPct: Double?
    /// Per-dropbox sample counts, sorted by dropbox name. Powers the Connects tab
    /// and the Overview "Top Observers" ranked list.
    public let byDropbox: [DropboxSummaryPayload]
    /// Shipped NeuronKit capability names from CognitionKit's compile-time constant.
    public let capabilities: [String]

    public init(
        monitoringEnabled: Bool,
        uptimeSeconds: Int,
        estateCount: Int,
        totalMetrics: Int,
        totalEvents: Int,
        storeSizeBytes: Int64,
        storePageCount: Int? = nil,
        storeFreelistPageCount: Int? = nil,
        storeWalFrameCount: Int? = nil,
        storeCacheHitRatio: Double? = nil,
        storeTransactionCommitCount: Int64? = nil,
        storeRowCount: Int? = nil,
        rssMb: Double? = nil,
        cpuUserMs: Double? = nil,
        rpcCount: Int? = nil,
        connections: Int? = nil,
        protoVersion: String? = nil,
        kernelBackend: String? = nil,
        rpcRate: Double? = nil,
        cpuPct: Double? = nil,
        byDropbox: [DropboxSummaryPayload] = [],
        capabilities: [String] = []
    ) {
        self.monitoringEnabled = monitoringEnabled
        self.uptimeSeconds = uptimeSeconds
        self.estateCount = estateCount
        self.totalMetrics = totalMetrics
        self.totalEvents = totalEvents
        self.storeSizeBytes = storeSizeBytes
        self.storePageCount = storePageCount
        self.storeFreelistPageCount = storeFreelistPageCount
        self.storeWalFrameCount = storeWalFrameCount
        self.storeCacheHitRatio = storeCacheHitRatio
        self.storeTransactionCommitCount = storeTransactionCommitCount
        self.storeRowCount = storeRowCount
        self.rssMb = rssMb
        self.cpuUserMs = cpuUserMs
        self.rpcCount = rpcCount
        self.connections = connections
        self.protoVersion = protoVersion
        self.kernelBackend = kernelBackend
        self.rpcRate = rpcRate
        self.cpuPct = cpuPct
        self.byDropbox = byDropbox
        self.capabilities = capabilities
    }
}
