// HTTPReadAPITests.swift
//
// The loopback HTTP read-API returns the MOOT_MGR SPEC §13 Routes payload
// shapes from a seeded ObserverSink store, binds 127.0.0.1 only, and gates the
// HTTP control surface behind a bearer token + Origin check.
//
// The tests drive the REAL server over a real loopback TCP connection (a tiny
// URLSession/raw-socket client), against a started ResidentHost backed by a
// temp SQLite store with caller-supplied timestamps — no mocks for the wire.
// The pure Origin, constant-time and connection-gate checks, which open no
// socket, are in the unit target's HTTPReadAPITests.swift; the pure Host check is
// in its HTTPRequestGateTests.swift.

import Testing
import Foundation
import ObserverSink
@testable import MootManager
@testable import MootManagerTestSupport

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

// MARK: - Read endpoints

struct HTTPReadAPIReadTests {

    /// The lexicon response has vocabulary arrays and sorted acceptance lists (MOOT_MGR_SPEC line 871).
    @Test func lexiconEndpointServesSortedAcceptance() async throws {
        let (host, port) = try await httpReadAPIMakeStartedHost()
        defer { Task { await host.stop() } }
        let (status, body) = try await integrationLoopbackRequest(port: port, method: "GET", path: "/api/lexicon")
        #expect(status == 200)
        let object = try #require(JSONSerialization.jsonObject(with: Data(body.utf8)) as? [String: Any])
        _ = try #require(object["nouns"] as? [String])
        _ = try #require(object["verbs"] as? [String])
        _ = try #require(object["adjectives"] as? [String])
        let acceptance = try #require(object["acceptance"] as? [String: [String]])
        // At least one list must hold two or more verbs, or the sort check proves nothing.
        #expect(acceptance.values.contains { $0.count >= 2 },
                "some noun must accept two or more verbs for the order to be checked")
        for list in acceptance.values { #expect(list == list.sorted()) }
    }

    @Test("GET /api/packets is retired while GET /api/server remains healthy")
    func workPacketRouteIsRetired() async throws {
        let (host, port) = try await httpReadAPIMakeStartedHost()
        defer { Task { await host.stop() } }

        let (retiredStatus, _) = try await integrationLoopbackRequest(port: port, method: "GET", path: "/api/packets")
        #expect(retiredStatus == 404)

        let (serverStatus, _) = try await integrationLoopbackRequest(port: port, method: "GET", path: "/api/server")
        #expect(serverStatus == 200)
    }

    @Test("GET /api/server returns the server summary shape from a seeded store")
    func serverEndpoint() async throws {
        let (host, port) = try await httpReadAPIMakeStartedHost { store in
            try await store.setMonitoringEnabled(true)
            try await store.insertMetric(name: "m", value: 1, tags: [:], ts: 100, dropboxID: "d")
            try await store.insertEvent(kind: "capture", nounType: 1, rowID: UUID().uuidString,
                                        estate: "estate-x", ts: 200, dropboxID: "d")
        }
        defer { Task { await host.stop() } }

        let (status, body) = try await integrationLoopbackRequest(port: port, method: "GET", path: "/api/server")
        #expect(status == 200)
        let payload = try JSONDecoder().decode(ServerPayload.self, from: Data(body.utf8))
        #expect(payload.monitoringEnabled == true)
        #expect(payload.totalMetrics == 1)
        #expect(payload.totalEvents == 1)
        #expect(payload.estateCount == 1)
        // uptime = clock(2000) - startInstant(1000) = 1000s.
        #expect(payload.uptimeSeconds == 1000)
        #expect(payload.storeSizeBytes > 0)
    }

    @Test("GET /api/estates returns per-estate event rollups, sorted")
    func estatesEndpoint() async throws {
        let (host, port) = try await httpReadAPIMakeStartedHost { store in
            try await store.insertEvent(kind: "capture", nounType: 1, rowID: UUID().uuidString,
                                        estate: "beta", ts: 100, dropboxID: "d")
            try await store.insertEvent(kind: "think", nounType: 2, rowID: UUID().uuidString,
                                        estate: "alpha", ts: 200, dropboxID: "d")
            try await store.insertEvent(kind: "think", nounType: 2, rowID: UUID().uuidString,
                                        estate: "alpha", ts: 300, dropboxID: "d")
        }
        defer { Task { await host.stop() } }

        let (status, body) = try await integrationLoopbackRequest(port: port, method: "GET", path: "/api/estates")
        #expect(status == 200)
        let payload = try JSONDecoder().decode(EstatesPayload.self, from: Data(body.utf8))
        #expect(payload.estates.count == 2)
        // Sorted by id: alpha, beta.
        #expect(payload.estates[0].id == "alpha")
        #expect(payload.estates[0].eventCount == 2)
        #expect(payload.estates[1].id == "beta")
        #expect(payload.estates[1].eventCount == 1)
        // lastEventTs present for alpha (newest = ts 300).
        #expect(payload.estates[0].lastEventTs?.hasPrefix("1970-01-01T00:05:00") == true)
    }

    @Test("GET /api/events returns recent events newest-first")
    func eventsEndpoint() async throws {
        let (host, port) = try await httpReadAPIMakeStartedHost { store in
            for i in 0..<3 {
                try await store.insertEvent(kind: "capture", nounType: i, rowID: UUID().uuidString,
                                            estate: "e", ts: Double(100 + i), dropboxID: "d")
            }
        }
        defer { Task { await host.stop() } }

        let (status, body) = try await integrationLoopbackRequest(port: port, method: "GET", path: "/api/events")
        #expect(status == 200)
        let payload = try JSONDecoder().decode(EventsPayload.self, from: Data(body.utf8))
        #expect(payload.events.count == 3)
        // Newest first: ts=102 nounType=2 leads.
        #expect(payload.events[0].nounType == 2)
        #expect(payload.events[2].nounType == 0)
    }

    @Test("GET /api/config returns the monitoring config shape")
    func configEndpoint() async throws {
        let (host, port) = try await httpReadAPIMakeStartedHost { store in
            try await store.setMonitoringEnabled(true)
        }
        defer { Task { await host.stop() } }

        let (status, body) = try await integrationLoopbackRequest(port: port, method: "GET", path: "/api/config")
        #expect(status == 200)
        let payload = try JSONDecoder().decode(ConfigPayload.self, from: Data(body.utf8))
        #expect(payload.monitoringEnabled == true)
        #expect(payload.retentionSeconds == 1000)        // configured window
        // No retention pass run yet → epoch-zero sentinel.
        #expect(payload.retentionCutoff == "1970-01-01T00:00:00.000Z")
    }

    @Test("Unknown path returns 404")
    func unknownPath() async throws {
        let (host, port) = try await httpReadAPIMakeStartedHost()
        defer { Task { await host.stop() } }
        let (status, _) = try await integrationLoopbackRequest(port: port, method: "GET", path: "/api/nope")
        #expect(status == 404)
    }

}
