// MootManager+ServerPayload.swift
//
// The `GET /api/server` payload builder.

import Foundation
import MootProductIdentity
import OSLog
import ObserverSink
import PersistenceKit
import AriaLexiconLib
import CognitionKit
import LatticeLib

extension MootManager {
    // MARK: - HTTP read-API payload builders
    //
    // These project the store's current contents into the read-plane route payload
    // shapes (MOOT_MGR_SPEC §13, Routes; MOOT_MGR_INTERFACE §6, HTTP read routes).
    // All are metadata-only (counts, enums, ISO-8601 strings), so the
    // content-safety invariant (MOOT_MGR_SPEC §13, HTTP read plane)
    // is enforced at the boundary: nothing that could carry rung/memory content is read or projected.

    /// Build the `GET /api/server` payload.
    ///
    /// Includes live process metrics (RSS, CPU, RPC count, connections, protocol
    /// version, kernel backend) when the corresponding server.* and
    /// substrate.kernel.backend_selected samples exist in the store. All server-metric
    /// fields default to nil when no samples exist — the dashboard renders n/a chips
    /// for nil fields rather than fabricating values.
    ///
    /// - Parameters:
    ///   - now: Current time, stamped on the DB-health snapshot (caller owns the clock).
    ///   - uptimeSeconds: Whole seconds the resident host has been running.
    /// - Returns: A `ServerPayload`.
    /// - Throws: `StorageError` / `ManagerError.notStarted`.
    public func serverPayload(now: Date, uptimeSeconds: Int) async throws -> ServerPayload {
        let store = try requireStore()
        let monitoringEnabled = try await store.isMonitoringEnabled()
        // countMetrics() issues a SQL COUNT(*) — no row decoding.
        let totalMetrics = try await store.countMetrics()
        let events = try await store.queryEvents(dropboxID: nil)
        let estateCount = Set(events.map(\.estate)).count
        let health = try await store.storageStats(now: now)

        let latestByName = try await Self.latestServerMetrics(store: store)

        let rssMb       = latestByName["server.rss_mb"].map { $0.0.value }
        let cpuUserMs   = latestByName["server.cpu_user_ms"].map { $0.0.value }
        // Sample values are untrusted and Int() would trap on NaN/inf/out-of-range;
        // saturate like the Rust port's `as i64` instead.
        let rpcCount    = latestByName["server.rpc_count"].map { $0.0.value.clampedInt(rounding: .towardZero, in: Int.min...Int.max) }
        let connections = latestByName["server.connections"].map { $0.0.value.clampedInt(rounding: .towardZero, in: Int.min...Int.max) }
        // protoVersion is carried in the "version" tag on the server.proto_version sample.
        let protoVersion  = latestByName["server.proto_version"].flatMap { $0.0.tags["version"] }
        // kernelBackend is carried in the "backend" tag on the backend_selected sample.
        let kernelBackend = latestByName["substrate.kernel.backend_selected"].flatMap { $0.0.tags["backend"] }

        let (rpcRate, cpuPct) = Self.serverRates(latestByName)
        let byDropbox = try await dropboxSummaries(store: store, events: events)

        // --- NeuronKit capabilities from CognitionKit compile-time constant ---
        // shippedNeuronKitCapabilities is a Set<NeuronKitCapability> defined as a let
        // constant in CognitionKit. Sorted for stable JSON output.
        let capabilities = shippedNeuronKitCapabilities.map(\.rawValue).sorted()

        return ServerPayload(
            monitoringEnabled: monitoringEnabled,
            uptimeSeconds: uptimeSeconds,
            estateCount: estateCount,
            totalMetrics: totalMetrics,
            totalEvents: events.count,
            storeSizeBytes: health?.logicalSizeBytes ?? 0,
            storePageCount: health?.pageCount,
            storeFreelistPageCount: health?.freelistPageCount,
            storeWalFrameCount: health?.walFrameCount,
            storeCacheHitRatio: health?.cacheHitRatio,
            storeTransactionCommitCount: health?.transactionCommitCount,
            storeRowCount: health?.rowCount,
            rssMb: rssMb,
            cpuUserMs: cpuUserMs,
            rpcCount: rpcCount,
            connections: connections,
            protoVersion: protoVersion,
            kernelBackend: kernelBackend,
            rpcRate: rpcRate,
            cpuPct: cpuPct,
            byDropbox: byDropbox,
            capabilities: capabilities
        )
    }
}
