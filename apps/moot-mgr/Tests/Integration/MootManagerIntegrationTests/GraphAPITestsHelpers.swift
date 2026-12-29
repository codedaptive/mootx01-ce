// GraphAPITestsHelpers.swift
//
// Shared helpers for GraphAPITests: a started host on an OS-assigned loopback port,
// loopback reads of /api/graph, and the VizGraph signal seed.

import Testing
import Foundation
import ObserverSink
@testable import MootManager
@testable import MootManagerTestSupport

// MARK: - Helpers (a started host on an OS-assigned loopback port)

private let grToken = "0123456789abcdef0123456789abcdef"

func graphAPIMakeStartedHost(
    seed: (StatsStore) async throws -> Void = { _ in }
) async throws -> (host: ResidentHost, port: UInt16) {
    let estates = integrationTempEstatesDir(tag: "mm-estates")
    let cfg = ResidentHostConfig(
        manager: ManagerConfig(storeURL: integrationTempStoreURL(tag: "moot-mgr-graph"), retentionWindow: 1000),
        httpPort: 0,
        controlToken: grToken,
        controlSocketPath: integrationTempSocketPath(tag: "mm-gr"),
        estatesDirectory: estates,
        estateKeyService: testEstateKeyService(for: estates),
        postureSource: .defaultEstate
    )
    let host = makeTestHost(config: cfg, startInstant: Date(timeIntervalSince1970: 1000),
                            clock: { Date(timeIntervalSince1970: 2000) })
    try await startTestHost(host)
    await host.managerHandle().useFDCFacts(FakeFDCFacts())
    let store = try await host.managerHandle().statsStore()
    try await seed(store)
    let port = await host.boundHTTPPort()
    return (host, port)
}

func graphAPIHttpGET(port: UInt16, path: String) async throws
    -> (status: Int, contentType: String?, body: String)
{
    // Raw-socket client (see LoopbackHTTPTestClient): URLSession.shared times
    // out against 127.0.0.1 on the macos-26 CI runner.
    let r = try await loopbackHTTP(port: port, path: path)
    return (r.status, r.headers["content-type"], r.body)
}

func graphAPIJsonObject(port: UInt16, path: String) async throws -> [String: Any] {
    let r = try await loopbackHTTP(port: port, path: path)
    return (try JSONSerialization.jsonObject(with: Data(r.body.utf8)) as? [String: Any]) ?? [:]
}

/// Seed the five canonical VizGraph signals for one estate.
///
/// graphPayload() derives dropboxIDs from events, so an event with the matching
/// dropboxID must be present for the metrics to be found via the indexed query
/// path.
func graphAPISeedVizGraph(_ store: StatsStore, estate: String) async throws {
    // Seed a matching event so graphPayload()'s event-derived dropboxID lookup
    // finds "substrateml" and queries the viz metrics below.
    try await store.insertEvent(kind: "capture", nounType: 0, rowID: "",
                                estate: estate, ts: 90, dropboxID: "substrateml")
    try await store.insertMetric(name: "community.assignment", value: 3,
                                 tags: ["estate": estate, "node_count": "12", "community_count": "3"],
                                 ts: 100, dropboxID: "substrateml")
    try await store.insertMetric(name: "centrality.score", value: 1.0,
                                 tags: ["estate": estate, "node_count": "12"],
                                 ts: 110, dropboxID: "substrateml")
    try await store.insertMetric(name: "anomaly.flag", value: 2.4,
                                 tags: ["estate": estate, "method": "z_score"],
                                 ts: 120, dropboxID: "substrateml")
    try await store.insertMetric(name: "nmf.factor", value: 0.07,
                                 tags: ["estate": estate, "rank": "4"],
                                 ts: 130, dropboxID: "substrateml")
    try await store.insertMetric(name: "edge.decayed_weight", value: 0.85,
                                 tags: ["estate": estate, "elapsed_seconds": "60"],
                                 ts: 140, dropboxID: "substrateml")
}
