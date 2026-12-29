// Test file over 150 lines: one suite, kept whole (small-files rule 4 allows tests to 300).
// The route tests keep the complete snapshot and hand-worked wire examples together.
import Foundation
import Testing
import ObserverSink
@testable import MootManager
@testable import MootManagerTestSupport

private let levelEstate = "aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa"
private let w1 = "10000000-0000-0000-0000-000000000001"
private let w2 = "10000000-0000-0000-0000-000000000002"
private let r1 = "20000000-0000-0000-0000-000000000001"
private let r2 = "20000000-0000-0000-0000-000000000002"
private let r3 = "20000000-0000-0000-0000-000000000003"
private let d1 = "30000000-0000-0000-0000-000000000001"
private let d2 = "30000000-0000-0000-0000-000000000002"
private let d3 = "30000000-0000-0000-0000-000000000003"
private let d4 = "30000000-0000-0000-0000-000000000004"
private let d5 = "30000000-0000-0000-0000-000000000005"

private let levelSnapshot = """
{"structurePending":false,"generatedTs":"2026-07-09T00:00:00Z","communities":[],
 "wings":[{"id":"\(w1)","name":"Atrium","hidden":false,"liveDrawerCount":4},
          {"id":"\(w2)","name":"SecretWing","hidden":true,"liveDrawerCount":1}],
 "rooms":[{"id":"\(r1)","wingId":"\(w1)","name":"Reading","hidden":false,"liveDrawerCount":3},
          {"id":"\(r2)","wingId":"\(w1)","name":"HiddenRoom","hidden":true,"liveDrawerCount":1},
          {"id":"\(r3)","wingId":"\(w2)","hidden":true,"liveDrawerCount":1}],
 "chestGroups":[{"id":"\(r1)/0","roomId":"\(r1)","hidden":false,"liveDrawerCount":1},
                {"id":"\(r1)/1","roomId":"\(r1)","hidden":true,"liveDrawerCount":1},
                {"id":"\(r2)/0","roomId":"\(r2)","hidden":true,"liveDrawerCount":1}],
 "nodes":[
  {"id":"\(d1)","nounType":0,"roomId":"\(r1)","chestGroupId":"\(r1)/0","createdTs":"2026-01-01T00:00:00Z","lastActiveTs":"2026-01-04T00:00:00Z","sensitivity":"normal","udcCode":"001","trust":"verbatim","state":"active","confidence":"high","factCount":2,"centrality":0.9,"communityId":1,"representative":true},
  {"id":"\(d2)","nounType":0,"roomId":"\(r1)","chestGroupId":"\(r1)/1","createdTs":"2026-01-02T00:00:00Z","lastActiveTs":"2026-01-05T00:00:00Z","sensitivity":"restricted","udcCode":"999","factCount":1,"centrality":0.5,"communityId":1,"representative":false},
  {"id":"\(d3)","nounType":0,"roomId":"\(r1)","createdTs":"2026-01-03T00:00:00Z","lastActiveTs":"2026-01-06T00:00:00Z","factCount":0,"centrality":0.2,"communityId":1,"representative":false},
  {"id":"\(d4)","nounType":0,"roomId":"\(r2)","chestGroupId":"\(r2)/0","createdTs":"2025-12-31T00:00:00Z","lastActiveTs":"2026-01-07T00:00:00Z"},
  {"id":"\(d5)","nounType":0,"roomId":"\(r3)","createdTs":"2026-02-01T00:00:00Z","lastActiveTs":"2026-02-02T00:00:00Z"},
  {"id":"30000000-0000-0000-0000-000000000006","nounType":0}],
 "edges":[
  {"source":"\(d1)","target":"\(d2)","edgeType":"tunnel","weight":1,"decayedWeight":1,"tombstonedTs":null},
  {"source":"\(d2)","target":"\(d4)","edgeType":"tunnel","weight":1,"decayedWeight":1,"tombstonedTs":null},
  {"source":"\(d3)","target":"\(d5)","edgeType":"tunnel","weight":1,"decayedWeight":1,"tombstonedTs":null},
  {"source":"\(d1)","target":"\(d5)","edgeType":"kgFact","weight":1,"decayedWeight":1,"tombstonedTs":null},
  {"source":"\(d1)","target":"\(d3)","edgeType":"nmf_bond","weight":1,"decayedWeight":1,"tombstonedTs":null},
  {"source":"\(d2)","target":"\(d3)","edgeType":"tunnel","weight":1,"decayedWeight":1,"tombstonedTs":"2026-01-08T00:00:00Z"}]}
"""

private func levelHost(snapshot: Bool) async throws -> (RouteUnionFakeDaemon, ResidentHost) {
    let entry = EstateAdminEntry(estateUUID: levelEstate, estateName: "Estate", kind: "GLK",
                                 backend: "SQLite", mountState: "mounted", dutyState: "running")
    let body = try JSONEncoder().encode(EstateAdminPayload(hosted: [entry]))
    let daemon = try RouteUnionFakeDaemon(routes: ["/api/admin/estates":
        RouteUnionDaemonResponse(status: 200, headers: ["Content-Type": "application/json"], body: body)])
    daemon.start()
    let fixture = try TopologyRouteHost(daemonBase: "http://127.0.0.1:\(daemon.port)")
    let host = try await fixture.start()
    if snapshot {
        let store = try await host.managerHandle().statsStore()
        try await store.writeTopologySnapshot(estate: "AAAAAAAA-AAAA-AAAA-AAAA-AAAAAAAAAAAA",
            generatedAt: Date(timeIntervalSince1970: 1000), payload: Data(levelSnapshot.utf8))
    }
    return (daemon, host)
}

@Suite struct TopologyLevelRouteTests {
    @Test(arguments: ["wings", "wing", "room", "unknown"])
    func topologyLevels(level: String) async throws {
        let (daemon, host) = try await levelHost(snapshot: true)
        defer { daemon.stop(); Task { await host.stop() } }
        let query = level == "wings" ? "level=wings" : level == "wing" ? "level=wing&focus=\(w1)" :
            level == "room" ? "level=room&focus=\(r1)" : "level=wing&focus=missing"
        let response = try await loopbackHTTP(port: await host.boundHTTPPort(), path: "/api/graph?estate=\(levelEstate)&\(query)")
        #expect(response.status == 200)
        #expect(!response.body.contains("SecretWing"))
        #expect(!response.body.contains("HiddenRoom"))
        let body = try #require(JSONSerialization.jsonObject(with: Data(response.body.utf8)) as? [String: Any])
        #expect(body["wireShape"] as? String == "topology-v4")
        #expect(body["level"] as? String == (level == "unknown" ? "wing" : level))
        #expect(body["estate"] as? String == levelEstate)
        #expect(body["structurePending"] as? Bool == false)
        #expect(body["generatedTs"] as? String == "2026-07-09T00:00:00Z")
        #expect(body["totalDrawerCount"] as? Int == 6)
        #expect(body["truncated"] as? Bool == false)
        #expect(body["focus"] as? String == (level == "wings" ? nil : level == "wing" ? w1 : level == "room" ? r1 : "missing"))
        let wings = try #require(body["wings"] as? [[String: Any]])
        let rooms = try #require(body["rooms"] as? [[String: Any]])
        let groups = try #require(body["chestGroups"] as? [[String: Any]])
        let drawers = try #require(body["drawers"] as? [[String: Any]])
        let edges = try #require(body["edges"] as? [[String: Any]])
        let wingBridges = try #require(body["wingBridges"] as? [[String: Any]])
        let roomBridges = try #require(body["roomBridges"] as? [[String: Any]])
        for room in rooms {
            let id = try #require(room["id"] as? String)
            let wing = try #require(room["wingId"] as? String)
            #expect(!id.contains(wing))
        }
        if level == "unknown" {
            #expect(wings.isEmpty && rooms.isEmpty && groups.isEmpty && drawers.isEmpty && edges.isEmpty && wingBridges.isEmpty && roomBridges.isEmpty)
            return
        }
        #expect(wings.count == (level == "wings" ? 2 : 1))
        let firstWing = try #require(wings.first)
        #expect(firstWing["id"] as? String == w1)
        #expect(firstWing["label"] as? String == "Atrium")
        #expect(firstWing["hidden"] as? Bool == false)
        #expect(firstWing["roomCount"] as? Int == 2)
        #expect(firstWing["drawerCount"] as? Int == 4)
        #expect(firstWing["tunnelCount"] as? Int == 3)
        #expect(firstWing["kgFactCount"] as? Int == 1)
        #expect(firstWing["createdTs"] as? String == "2025-12-31T00:00:00Z")
        #expect(firstWing["lastActiveTs"] as? String == "2026-01-07T00:00:00Z")
        if level == "wings" {
            let hidden = try #require(wings.last)
            #expect(hidden["id"] as? String == w2)
            #expect(hidden["label"] == nil)
            #expect(hidden["hidden"] as? Bool == true)
            #expect(hidden["roomCount"] as? Int == 1)
            #expect(hidden["drawerCount"] as? Int == 1)
            #expect(hidden["tunnelCount"] as? Int == 1)
            #expect(hidden["kgFactCount"] as? Int == 1)
            #expect(hidden["createdTs"] as? String == "2026-02-01T00:00:00Z")
            #expect(hidden["lastActiveTs"] as? String == "2026-02-02T00:00:00Z")
            #expect(wingBridges.count == 2)
            #expect(wingBridges.map { $0["edgeType"] as? String } == ["kgFact", "tunnel"])
            for bridge in wingBridges {
                #expect(bridge["source"] as? String == w1)
                #expect(bridge["target"] as? String == w2)
                #expect(bridge["edgeCount"] as? Int == 1)
            }
            #expect(rooms.isEmpty && groups.isEmpty && drawers.isEmpty && edges.isEmpty && roomBridges.isEmpty)
            return
        }
        #expect(wingBridges.isEmpty)
        #expect(rooms.count == (level == "wing" ? 2 : 1))
        let room = try #require(rooms.first)
        #expect(room["id"] as? String == r1)
        #expect(room["wingId"] as? String == w1)
        #expect(room["label"] as? String == "Reading")
        #expect(room["hidden"] as? Bool == false)
        #expect(room["chestGroupCount"] as? Int == 2)
        #expect(room["drawerCount"] as? Int == 3)
        #expect(room["tunnelCount"] as? Int == 3)
        #expect(room["kgFactCount"] as? Int == 1)
        #expect(room["createdTs"] as? String == "2026-01-01T00:00:00Z")
        #expect(room["lastActiveTs"] as? String == "2026-01-06T00:00:00Z")
        if level == "wing" {
            let hidden = try #require(rooms.last)
            #expect(hidden["id"] as? String == r2)
            #expect(hidden["wingId"] as? String == w1)
            #expect(hidden["label"] == nil)
            #expect(hidden["hidden"] as? Bool == true)
            #expect(hidden["chestGroupCount"] as? Int == 1)
            #expect(hidden["drawerCount"] as? Int == 1)
            #expect(hidden["tunnelCount"] as? Int == 1)
            #expect(hidden["kgFactCount"] as? Int == 0)
            #expect(hidden["createdTs"] as? String == "2025-12-31T00:00:00Z")
            #expect(hidden["lastActiveTs"] as? String == "2026-01-07T00:00:00Z")
            let bridge = try #require(roomBridges.first)
            #expect(roomBridges.count == 1)
            #expect(bridge["source"] as? String == r1)
            #expect(bridge["target"] as? String == r2)
            #expect(bridge["edgeType"] as? String == "tunnel")
            #expect(bridge["edgeCount"] as? Int == 1)
            #expect(groups.isEmpty && drawers.isEmpty && edges.isEmpty)
            return
        }
        #expect(roomBridges.isEmpty)
        #expect(groups.map { $0["id"] as? String } == ["\(r1)/0", "\(r1)/1"])
        #expect(groups.map { $0["hidden"] as? Bool } == [false, true])
        for group in groups {
            #expect(group["label"] == nil)
            #expect(group["roomId"] as? String == r1)
            #expect(group["drawerCount"] as? Int == 1)
        }
        #expect(drawers.map { $0["id"] as? String } == [d1, d2, d3])
        let normal = try #require(drawers.first { $0["id"] as? String == d1 })
        let restricted = try #require(drawers.first { $0["id"] as? String == d2 })
        #expect(normal["udcCode"] as? String == "001")
        #expect(normal["chestGroupId"] as? String == "\(r1)/0")
        #expect(normal["trust"] as? String == "verbatim")
        #expect(normal["state"] as? String == "active")
        #expect(normal["confidence"] as? String == "high")
        #expect(normal["factCount"] as? Int == 2)
        #expect(restricted["udcCode"] == nil)
        #expect(restricted["chestGroupId"] as? String == "\(r1)/1")
        for drawer in drawers {
            #expect(drawer["roomId"] as? String == r1)
            #expect(drawer["tombstonedTs"] == nil)
            #expect(drawer["label"] == nil)
        }
        #expect(edges.count == 2)
        #expect(Set(edges.compactMap { $0["edgeType"] as? String }) == Set(["tunnel", "nmf_bond"]))
        #expect(edges.contains { $0["source"] as? String == d1 && $0["target"] as? String == d2 && $0["edgeType"] as? String == "tunnel" })
        #expect(edges.contains { $0["source"] as? String == d1 && $0["target"] as? String == d3 && $0["edgeType"] as? String == "nmf_bond" })
    }

    @Test(arguments: [("estate", "unknown topology level"), ("community", "unknown topology level"),
                      ("local", "unknown topology level"), ("bogus", "unknown topology level"),
                      ("wing", "topology focus required"), ("room", "topology focus required")])
    func topologyLevelErrors(level: String, error: String) async throws {
        let (daemon, host) = try await levelHost(snapshot: true)
        defer { daemon.stop(); Task { await host.stop() } }
        let response = try await loopbackHTTP(port: await host.boundHTTPPort(), path: "/api/graph?estate=\(levelEstate)&level=\(level)")
        #expect(response.status == 400)
        let body = try #require(JSONSerialization.jsonObject(with: Data(response.body.utf8)) as? [String: String])
        #expect(body == ["error": error])
        #expect(!response.body.contains("SecretWing") && !response.body.contains("HiddenRoom"))
    }

    @Test func topologyLevelPending() async throws {
        let (daemon, host) = try await levelHost(snapshot: false)
        defer { daemon.stop(); Task { await host.stop() } }
        let response = try await loopbackHTTP(port: await host.boundHTTPPort(), path: "/api/graph?estate=\(levelEstate)&level=wings")
        #expect(response.status == 200)
        #expect(!response.body.contains("SecretWing") && !response.body.contains("HiddenRoom"))
        let body = try #require(JSONSerialization.jsonObject(with: Data(response.body.utf8)) as? [String: Any])
        #expect(body["wireShape"] as? String == "topology-v4")
        #expect(body["level"] as? String == "wings")
        #expect(body["estate"] as? String == levelEstate)
        #expect(body["structurePending"] as? Bool == true)
        #expect(body["generatedTs"] == nil)
        #expect(body["totalDrawerCount"] as? Int == 0)
        #expect(body["truncated"] as? Bool == false)
        for key in ["wings", "rooms", "chestGroups", "drawers", "edges", "wingBridges", "roomBridges"] {
            #expect((body[key] as? [Any])?.isEmpty == true)
        }
    }
}
