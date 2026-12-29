import Foundation
import Testing
import ObserverSink
@testable import MootManager
@testable import MootManagerTestSupport

private let topologyIDs = [
    "aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa",
    "bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb",
    "cccccccc-cccc-cccc-cccc-cccccccccccc",
]

private func topologyDaemon(_ ids: [String]) throws -> RouteUnionFakeDaemon {
    let entries = ids.enumerated().map { index, id in
        EstateAdminEntry(estateUUID: id, estateName: "estate-\(index)", kind: "GLK",
                         backend: "SQLite", mountState: "mounted", dutyState: "running")
    }
    let body = try JSONEncoder().encode(EstateAdminPayload(hosted: entries))
    let daemon = try RouteUnionFakeDaemon(routes: [
        "/api/admin/estates": RouteUnionDaemonResponse(
            status: 200, headers: ["Content-Type": "application/json"], body: body)
    ])
    daemon.start()
    return daemon
}

@Suite struct TopologyEstatesRouteTests {
    @Test func estatesRouteCountsSnapshot() async throws {
        let daemon = try topologyDaemon(topologyIDs)
        defer { daemon.stop() }
        let fixture = try TopologyRouteHost(daemonBase: "http://127.0.0.1:\(daemon.port)")
        let host = try await fixture.start()
        defer { Task { await host.stop() } }
        let store = try await host.managerHandle().statsStore()
        try await store.writeTopologySnapshot(
            estate: "AAAAAAAA-AAAA-AAAA-AAAA-AAAAAAAAAAAA", generatedAt: Date(timeIntervalSince1970: 1000),
            payload: Data("""
            {"nodes":[{"nounType":0},{"nounType":0},{"nounType":0},{"nounType":1}],
             "communities":[{},{}],"edges":[{"edgeType":"tunnel"},{"edgeType":"tunnel"},
             {"edgeType":"kgFact"},{"edgeType":"nmf_bond"},{"edgeType":"association"},{}],
             "wings":[{},{}],"rooms":[{},{},{}],
             "structurePending":false,"generatedTs":"2026-07-09T00:00:00Z"}
            """.utf8))
        let port = await host.boundHTTPPort()
        let response = try await loopbackHTTP(port: port, path: "/api/topology/estates")
        #expect(response.status == 200)
        let body = try #require(JSONSerialization.jsonObject(with: Data(response.body.utf8)) as? [String: Any])
        #expect(body["wireShape"] as? String == "topology-v4")
        let rows = try #require(body["estates"] as? [[String: Any]])
        try #require(rows.count == 3)
        #expect(rows.map { $0["id"] as? String } == topologyIDs.map { Optional($0) })
        #expect(rows.map { $0["label"] as? String } == ["estate-0", "estate-1", "estate-2"])
        #expect(rows.map { $0["primary"] as? Bool } == [true, false, false])
        #expect(rows[0]["structurePending"] as? Bool == false)
        #expect(rows[0]["drawerCount"] as? Int == 3)
        #expect(rows[0]["communityCount"] as? Int == 2)
        #expect(rows[0]["generatedTs"] as? String == "2026-07-09T00:00:00Z")
        let edges = try #require(rows[0]["edgeCounts"] as? [String: Int])
        #expect(edges == ["tunnel": 2, "kgFact": 1, "lattice": 1])
        #expect(rows[0]["wingCount"] as? Int == 2)
        #expect(rows[0]["roomCount"] as? Int == 3)
        for row in rows.dropFirst() {
            #expect(row["wingCount"] == nil)
            #expect(row["roomCount"] == nil)
        }
    }

    @Test(arguments: [false, true])
    func estatesRoutePendingWithoutSnapshot(pendingSnapshot: Bool) async throws {
        let daemon = try topologyDaemon([topologyIDs[0]])
        defer { daemon.stop() }
        let fixture = try TopologyRouteHost(daemonBase: "http://127.0.0.1:\(daemon.port)")
        let host = try await fixture.start()
        defer { Task { await host.stop() } }
        if pendingSnapshot {
            let store = try await host.managerHandle().statsStore()
            try await store.writeTopologySnapshot(
                estate: "AAAAAAAA-AAAA-AAAA-AAAA-AAAAAAAAAAAA", generatedAt: Date(timeIntervalSince1970: 1000),
                payload: Data(#"{"structurePending":true,"nodes":[{"nounType":0}],"communities":[{}],"edges":[],"generatedTs":"2026-07-09T00:00:00Z"}"#.utf8))
        }
        let response = try await loopbackHTTP(port: await host.boundHTTPPort(), path: "/api/topology/estates")
        #expect(response.status == 200)
        let body = try #require(JSONSerialization.jsonObject(with: Data(response.body.utf8)) as? [String: Any])
        let rows = try #require(body["estates"] as? [[String: Any]])
        try #require(rows.count == 1)
        #expect(rows[0]["structurePending"] as? Bool == true)
        for key in ["drawerCount", "communityCount", "edgeCounts", "generatedTs", "wingCount", "roomCount"] {
            #expect(rows[0][key] == nil)
        }
    }

    @Test func estatesRouteEmpty() async throws {
        let daemon = try topologyDaemon([])
        defer { daemon.stop() }
        let fixture = try TopologyRouteHost(daemonBase: "http://127.0.0.1:\(daemon.port)")
        let host = try await fixture.start()
        defer { Task { await host.stop() } }
        let response = try await loopbackHTTP(port: await host.boundHTTPPort(), path: "/api/topology/estates")
        #expect(response.status == 200)
        let body = try #require(JSONSerialization.jsonObject(with: Data(response.body.utf8)) as? [String: Any])
        #expect(body["wireShape"] as? String == "topology-v4")
        #expect((body["estates"] as? [Any])?.isEmpty == true)
    }
}
