// Test file over 150 lines: one suite, kept whole (small-files rule 4 allows tests to 300).
// PerfHealthTests.swift
//
// Verify: GET /api/perf-health returns a valid PerfHealthPayload for the
// empty-store case (pending:false, latestSample:nil, trend:[]) and the
// seeded case (latestSample reflects the inserted row, trend has one point).
//
// Follows the test idiom of ReviewPaneTests.swift (HTTP loopback path) and
// ServerPayloadMetricsTests.swift (direct MootManager path for sync seeding).

import Testing
import Foundation
import ObserverSink
@testable import MootManager
@testable import MootManagerTestSupport

// MARK: - PerfHealthTests (HTTP endpoint)

private let phToken = "b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4e5"

/// Spin up a ResidentHost with an optional store-seed callback, return (host, port).
private func makeStartedHost(
    tag: String = "default",
    seed: (StatsStore) async throws -> Void = { _ in }
) async throws -> (host: ResidentHost, port: UInt16) {
    let estates = integrationTempEstatesDir(tag: "mm-ph-est")
    let cfg = ResidentHostConfig(
        manager: ManagerConfig(storeURL: integrationTempStoreURL(tag: "moot-mgr-perf-health-\(tag)"),
                               retentionWindow: 1_000),
        httpPort: 0,
        controlToken: phToken,
        controlSocketPath: integrationTempSocketPath(tag: "mm-ph-\(tag)"),
        estatesDirectory: estates,
        estateKeyService: testEstateKeyService(for: estates),
        postureSource: .defaultEstate
    )
    let host = makeTestHost(config: cfg, startInstant: Date(timeIntervalSince1970: 1_000),
                            clock: { Date(timeIntervalSince1970: 2_000) })
    try await startTestHost(host)
    let store = try await host.managerHandle().statsStore()
    try await seed(store)
    let port = await host.boundHTTPPort()
    return (host, port)
}

private func httpGET(port: UInt16, path: String) async throws
    -> (status: Int, body: String)
{
    let r = try await loopbackHTTP(port: port, path: path)
    return (r.status, r.body)
}

// MARK: - HTTP endpoint tests

@Suite struct PerfHealthEndpointTests {

    @Test("GET /api/perf-health on empty store returns valid shape")
    func perfHealthEmptyStoreShape() async throws {
        let (host, port) = try await makeStartedHost(tag: "shape")
        defer { Task { await host.stop() } }

        let (status, body) = try await httpGET(port: port, path: "/api/perf-health")
        #expect(status == 200)

        let data = Data(body.utf8)
        let obj = try #require(try? JSONSerialization.jsonObject(with: data) as? [String: Any])
        // Required top-level fields must be present.
        #expect(obj["pending"] != nil, "missing pending field")
        #expect(obj["trend"] != nil, "missing trend field")
    }

    @Test("GET /api/perf-health empty store → pending:false, latestSample:null, trend:[]")
    func perfHealthEmptyStoreCounts() async throws {
        let (host, port) = try await makeStartedHost(tag: "counts")
        defer { Task { await host.stop() } }

        let (_, body) = try await httpGET(port: port, path: "/api/perf-health")
        let data = Data(body.utf8)
        let obj = try #require(try? JSONSerialization.jsonObject(with: data) as? [String: Any])

        let pending = try #require(obj["pending"] as? Bool)
        #expect(pending == false, "empty store should not be pending")

        let trend = try #require(obj["trend"] as? [Any])
        #expect(trend.isEmpty, "trend should be empty when no samples exist")

        // latestSample should be absent (JSON null / missing key) on an empty store.
        // JSONSerialization maps JSON null to NSNull.
        let sampleVal = obj["latestSample"]
        let isNullOrAbsent = sampleVal == nil || sampleVal is NSNull
        #expect(isNullOrAbsent, "latestSample should be null when no samples exist")
    }

    @Test("GET /api/perf-health reflects seeded ingest_p50_ms in latestSample and trend")
    func perfHealthReflectsSeededMetric() async throws {
        let estateUUID = UUID().uuidString
        let dropboxID = "perf-health-test"
        let sampleTs = 100_000.0   // epoch seconds

        let (host, port) = try await makeStartedHost(tag: "seed") { store in
            // Insert one ingest_p50_ms sample tagged with the estate UUID.
            // Using insertMetric directly for synchronous seeding (avoids
            // PersistenceStatsSink's unstructured Task race — see ServerPayloadMetricsTests).
            try await store.insertMetric(
                name: "neuronkit.perf_health.ingest_p50_ms",
                value: 42.5,
                tags: ["estate": estateUUID],
                ts: sampleTs,
                dropboxID: dropboxID
            )
            try await store.insertMetric(
                name: "neuronkit.perf_health.ingest_p95_ms",
                value: 88.0,
                tags: ["estate": estateUUID],
                ts: sampleTs,
                dropboxID: dropboxID
            )
            try await store.insertMetric(
                name: "neuronkit.perf_health.ingest_sample_count",
                value: 17.0,
                tags: ["estate": estateUUID],
                ts: sampleTs,
                dropboxID: dropboxID
            )
        }
        defer { Task { await host.stop() } }

        let (status, body) = try await httpGET(port: port, path: "/api/perf-health")
        #expect(status == 200)

        let data = Data(body.utf8)
        let obj = try #require(try? JSONSerialization.jsonObject(with: data) as? [String: Any])

        // latestSample must be present and contain ingestP50Ms.
        let sample = try #require(obj["latestSample"] as? [String: Any],
                                   "latestSample must be present when samples exist")
        let ingestP50 = try #require(sample["ingestP50Ms"] as? Double)
        #expect(abs(ingestP50 - 42.5) < 0.01, "ingestP50Ms should reflect seeded value")

        // trend must have one point with matching value.
        let trend = try #require(obj["trend"] as? [[String: Any]])
        #expect(trend.count == 1, "trend should have one point for one seeded row")
        let point = try #require(trend.first)
        let trendP50 = try #require(point["ingestP50Ms"] as? Double)
        #expect(abs(trendP50 - 42.5) < 0.01, "trend point should match seeded ingest_p50_ms")
    }
}
