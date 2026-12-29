// HTTPReadAPI+Routing.swift
//
// Routing a gated request to its response.

import Foundation
import MootProductIdentity
import OSLog
import LoopbackHTTP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

extension HTTPReadAPI {
    // MARK: - Routing

    /// Route a parsed request to a response.
    func route(_ request: HTTPRequest) async -> HTTPResponse {
        switch (request.method, request.path) {
        case ("GET", "/api/server"):
            return await jsonResponse { try await self.manager.serverPayload(
                now: self.clock(),
                uptimeSeconds: max(0, Int(self.clock().timeIntervalSince(self.startInstant)))
            ) }
        case ("GET", "/api/estates"):
            // Union local EstateAdmin rows with the daemon proxy's hosted rows
            // by case-insensitive UUID. The whole daemon entry wins a collision
            // in the local row's position; daemon-only rows follow in daemon order.
            // Unavailable or refused daemon responses leave the local section
            // unchanged. Both ports refuse non-200 (including 3xx) and bodies
            // reaching the 10 MiB cap; only body bytes count.
            // Read-only — the admin engine's mutating verbs live on the gated
            // control surface (MOOT_MGR SPEC §16).
            return await jsonResponse {
                let base = try await self.manager.estatesPayload()
                return EstatesPayload(
                    estates: base.estates,
                    admin: EstateAdminPayload.merged(local: await self.admin?.payload(), daemon: base.admin)
                )
            }
        case ("GET", "/api/config"):
            return await jsonResponse { try await self.manager.configPayload() }
        case ("GET", "/api/topology/estates"):
            // Per-estate topology counts over the /api/estates hosted rows
            // (wire shape topology-v4): ids, names, counts and timestamps only.
            return await topologyEstatesResponse()
        case ("GET", "/api/graph"):
            // Topology snapshot from the shared stats store, selected by the
            // optional ?estate= filter: the full graph, or a v4 level
            // (?level=wings|wing|room, HTTPReadAPI+TopologyLevel.swift). Before
            // the governor writes a snapshot either is structurePending:true
            // with nothing in it.
            return await graphResponse(query: request.query, now: clock())
        case ("GET", "/api/events"):
            // SSE live-tail (Accept: text/event-stream or ?stream=1) is handled
            // in serve(_:) before routing; here we serve the one-shot JSON
            // snapshot.
            return await jsonResponse { try await self.manager.eventsPayload() }
        case ("GET", "/api/lexicon"):
            // ARIA grammar + LatticeLib metadata as static JSON. All data is
            // compile-time constant (AriaLexiconLib enums, LatticeLib version).
            // No store access — safe to serve even before monitoring starts.
            return await jsonResponse { await self.manager.lexiconPayload() }
        case ("GET", "/api/lattice"):
            // Active lattice addresses (UDC/MDCC codes) with drawer counts,
            // proxied from ARIA_MCP and annotated with FDC heading labels.
            // Unreachable, refused, or undecodable responses yield an empty list
            // (pending:true), using the same status/redirect/size gates as estates.
            return await jsonResponse { await self.manager.latticePayload() }
        case ("GET", "/api/review"):
            // Recent estate activity summary: estate count, capture count, event
            // feed. Reads from the stats store — metadata only, no rung content.
            // Degrades to pending:false with zero counts on an empty store.
            return await jsonResponse { try await self.manager.reviewPayload() }
        case ("GET", "/api/perf-health"):
            // Daily performance-health indicator with trend, bounded by D6
            // (docs/decisions/DECISION_OBSERVER_AGGREGATION_2026-08-14.md).
            // Sources audit-derived timing samples from EstatePerformanceHealthDuty.
            // Optional ?estate= filter mirrors the /api/graph pattern.
            // Display only — no alerting, no general query surface, per D6
            // (docs/decisions/DECISION_OBSERVER_AGGREGATION_2026-08-14.md).
            let estate = Self.queryValue("estate", in: request.query)
            return await jsonResponse { try await self.manager.perfHealthPayload(estate: estate) }
        case ("GET", "/api/lane"):
            // The cached manager-lane status (S-555): metadata only, and never a
            // lane call. See the SECURITY BOUNDARY block in HTTPReadAPI.swift.
            return await laneConnectionResponse()
        case (_, let path) where path.hasPrefix(Self.laneRoutePrefix):
            // The gated feature routes: Bearer token for every method, then one
            // lane call. See the SECURITY BOUNDARY block in HTTPReadAPI.swift.
            return await laneRoute(request)
        case ("POST", let path) where path.hasPrefix("/api/control/"):
            return await handleControl(request)
        case ("GET", let path):
            // The read-plane web dashboard: a GET that is not an /api/*
            // route is matched against the static-asset allow-list
            // (StaticAssets.asset): the fixed paths "/", "/index.html",
            // "/app.css", "/app.js", "/three.min.js" and "/OrbitControls.js",
            // plus "/" + each module DashboardAssets/atlas.list names.
            // There is no directory mapping, so an
            // arbitrary path cannot traverse the filesystem. Anything off the
            // list is 404. Static serving rides the same loopback-only listener
            // and is read-only (MOOT_MGR SPEC §13, Routes).
            guard let asset = StaticAssets.asset(for: path) else { return .notFound }
            return .asset(contentType: asset.contentType, body: Data(asset.body.utf8))
        default:
            return .notFound
        }
    }

    /// Build a 200 JSON response from a throwing payload builder, mapping
    /// failures to 500. Keeps each route a one-liner.
    func jsonResponse<T: Encodable>(
        _ build: () async throws -> T
    ) async -> HTTPResponse {
        do {
            let data = try APIJSON.encode(try await build())
            return .json(status: 200, body: data)
        } catch {
            logger.error("read-API error: \(String(describing: error))")
            return .json(status: 500, body: Data(#"{"error":"internal"}"#.utf8))
        }
    }
}
