// HTTPServerTests: JSON-RPC round trips over the loopback transport, method and path
// routing, the graph route and the admin estates listing.

import Testing
import Foundation
@testable import AriaMCP

extension HTTPServerTests {

    // MARK: - Tests

    /// Guard, not fail-first: a subsequent HTTP search returns an impatient HTTP filing's id.
    @Test func httpFileMemoryThenSearchFindsTheFiling() async throws {
        let (kit, handle) = try await makeProvisionedKitAndHandle()
        defer { Task { try? await kit.close(handle) } }
        let dispatcher = ARIA_MCPDispatcher(
            info: .init(name: "ARIA_MCP", version: "test"),
            tooling: ToolDispatcher(kit: kit, handle: handle))
        let (port, stop) = try startServing(dispatcher)
        defer { stop() }

        let file = try #require(httpRequest(port: port, method: "POST", body: #"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"moot_file_memory","arguments":{"content":"Peregrine falcons dive at remarkable velocity.","subject":"Peregrine falcons dive at remarkable velocity.","location":"birds","impatient":true}}}"#))
        #expect(file.status == 200)
        let fileJSON = try #require(try JSONSerialization.jsonObject(with: file.body) as? [String: Any])
        let fileResult = try #require(fileJSON["result"] as? [String: Any])
        #expect(fileResult["isError"] as? Bool != true)
        let fileStructured = try #require(fileResult["structuredContent"] as? [String: Any])
        let fileData = try #require(fileStructured["data"] as? [String: Any])
        let memoryID = try #require(fileData["memory_id"] as? String)

        let search = try #require(httpRequest(port: port, method: "POST", body: #"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"moot_memory_search","arguments":{"query":"peregrine"}}}"#))
        #expect(search.status == 200)
        let searchJSON = try #require(try JSONSerialization.jsonObject(with: search.body) as? [String: Any])
        let searchResult = try #require(searchJSON["result"] as? [String: Any])
        #expect(searchResult["isError"] as? Bool != true)
        let searchStructured = try #require(searchResult["structuredContent"] as? [String: Any])
        let searchData = try #require(searchStructured["data"] as? [String: Any])
        let rows = try #require(searchData["results"] as? [[String: Any]])
        #expect(rows.contains { $0["memory_id"] as? String == memoryID })
    }

    /// Guard, not fail-first: HTTP ping identifies the mounted served estate.
    @Test func httpEstatePingRoundTrips() async throws {
        let (kit, handle) = try await makeProvisionedKitAndHandle()
        defer { Task { try? await kit.close(handle) } }
        let dispatcher = ARIA_MCPDispatcher(
            info: .init(name: "ARIA_MCP", version: "test"),
            tooling: ToolDispatcher(kit: kit, handle: handle))
        let (port, stop) = try startServing(dispatcher)
        defer { stop() }

        let ping = try #require(httpRequest(port: port, method: "POST", body: #"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"moot_estate_ping","arguments":{}}}"#))
        #expect(ping.status == 200)
        let json = try #require(try JSONSerialization.jsonObject(with: ping.body) as? [String: Any])
        let result = try #require(json["result"] as? [String: Any])
        #expect(result["isError"] as? Bool != true)
        let structured = try #require(result["structuredContent"] as? [String: Any])
        let data = try #require(structured["data"] as? [String: Any])
        #expect(data["state"] as? String == "mounted")
        #expect(data["estate_id"] as? String == handle.estateUUID.uuidString.lowercased())
    }

    @Test func httpInitializeRoundTrips() async throws {
        let dispatcher = try await makeDispatcher()
        let (port, stop) = try startServing(dispatcher)
        defer { stop() }

        let reqBody = #"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05"}}"#
        let result = try #require(httpRequest(port: port, method: "POST", body: reqBody))
        #expect(result.status == 200)
        let json = try #require(try JSONSerialization.jsonObject(with: result.body) as? [String: Any])
        #expect((json["jsonrpc"] as? String) == "2.0")
        let rpcResult = try #require(json["result"] as? [String: Any])
        let serverInfo = try #require(rpcResult["serverInfo"] as? [String: Any])
        #expect((serverInfo["name"] as? String) == "ARIA_MCP")
    }

    @Test func httpToolsListRoundTrips() async throws {
        let dispatcher = try await makeDispatcher()
        let (port, stop) = try startServing(dispatcher)
        defer { stop() }

        let reqBody = #"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#
        let result = try #require(httpRequest(port: port, method: "POST", body: reqBody))
        #expect(result.status == 200)
        let json = try #require(try JSONSerialization.jsonObject(with: result.body) as? [String: Any])
        let rpcResult = try #require(json["result"] as? [String: Any])
        let tools = try #require(rpcResult["tools"] as? [Any])
        #expect(!tools.isEmpty)
    }

    @Test func v2HTTPToolsListAndMonitoringStatusRoundTrip() async throws {
        let dispatcher = try await makeDispatcher()
        let (port, stop) = try startServing(dispatcher)
        defer { stop() }

        let listReply = try #require(httpRequest(
            port: port,
            method: "POST",
            body: #"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#
        ))
        #expect(listReply.status == 200)
        let listJSON = try #require(
            try JSONSerialization.jsonObject(with: listReply.body) as? [String: Any])
        let listResult = try #require(listJSON["result"] as? [String: Any])
        let listedNames = Set((try #require(listResult["tools"] as? [[String: Any]])).compactMap {
            $0["name"] as? String
        })
        let selectedNames = Set(ToolProjection.tools(environment: [:]).map(\.name))
        #expect(listedNames == selectedNames)
        #expect(listedNames.contains("moot_monitoring_status"))

        let callReply = try #require(httpRequest(
            port: port,
            method: "POST",
            body: #"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"moot_monitoring_status","arguments":{}}}"#
        ))
        #expect(callReply.status == 200)
        let callJSON = try #require(
            try JSONSerialization.jsonObject(with: callReply.body) as? [String: Any])
        let callResult = try #require(callJSON["result"] as? [String: Any])
        let structured = try #require(callResult["structuredContent"] as? [String: Any])
        #expect(structured["surface_version"] as? String == "v2")
        #expect(structured["tool"] as? String == "moot_monitoring_status")
        #expect((structured["meta"] as? [String: Any])?["effect"] as? String == "read")
    }

    @Test func httpNonPostReturns405() async throws {
        let dispatcher = try await makeDispatcher()
        let (port, stop) = try startServing(dispatcher)
        defer { stop() }

        // PUT is neither GET (handled by the GET routing block) nor POST
        // (the MCP transport path), so it reaches the method guard and gets 405.
        let result = try #require(httpRequest(port: port, method: "PUT", body: ""))
        #expect(result.status == 405)
    }

    @Test func httpUnknownGetPathReturns404() async throws {
        let dispatcher = try await makeDispatcher()
        let (port, stop) = try startServing(dispatcher)
        defer { stop() }

        // GET to an unknown path falls through the GET switch default case → 404.
        let result = try #require(httpRequest(port: port, method: "GET", body: ""))
        #expect(result.status == 404)
    }

    @Test func httpGraphNoSnapshotReturnsStructurePending() async throws {
        // No topologyReader wired → no snapshot in store → structurePending: true.
        // This is the correct behavior when the governor has not yet fired (daemon
        // just started) or no stats store is configured.
        let dispatcher = try await makeDispatcher()
        let (port, stop) = try startServing(dispatcher)
        defer { stop() }

        let result = try #require(httpRequest(port: port, method: "GET", body: "", path: "/api/graph"))
        #expect(result.status == 200)
        let json = try #require(try JSONSerialization.jsonObject(with: result.body) as? [String: Any])
        #expect((json["structurePending"] as? Bool) == true)
    }

    @Test func httpGraphReaderPayloadPassedThrough() async throws {
        // When a topologyReader returns a pre-built payload, GET /api/graph returns
        // it verbatim. Tests the injection path without needing a full governor run.
        let storedPayload = Data("""
        {"nodes":[{"id":"abc","nounType":0,"communityId":1,"centrality":0.5,"anomaly":false,"tombstonedTs":null}],
         "edges":[],"structurePending":false,"communities":[{"id":1,"size":1,"dominantUdcCode":"510"}],
         "generatedTs":"2026-01-01T00:00:00Z"}
        """.utf8)

        let dispatcher = try await makeDispatcher()
        let (port, stop) = try startServing(dispatcher, topologyReader: { _ in storedPayload })
        defer { stop() }

        let result = try #require(httpRequest(port: port, method: "GET", body: "", path: "/api/graph"))
        #expect(result.status == 200)
        let json = try #require(try JSONSerialization.jsonObject(with: result.body) as? [String: Any])
        #expect((json["structurePending"] as? Bool) == false)
        let nodes = try #require(json["nodes"] as? [[String: Any]])
        #expect(nodes.count == 1)
        #expect((nodes[0]["id"] as? String) == "abc")
        let communities = try #require(json["communities"] as? [[String: Any]])
        #expect(communities.count == 1)
        // generatedTs is forwarded verbatim — the transport is transparent.
        #expect((json["generatedTs"] as? String) == "2026-01-01T00:00:00Z")
    }

    @Test func httpAdminEstatesHostedListIncludesOpenedEstate() async throws {
        let dispatcher = try await makeDispatcher()
        let (port, stop) = try startServing(dispatcher)
        defer { stop() }

        let result = try #require(httpRequest(port: port, method: "GET", body: "", path: "/api/admin/estates"))
        #expect(result.status == 200)
        let json = try #require(try JSONSerialization.jsonObject(with: result.body) as? [String: Any])
        let hosted = try #require(json["hosted"] as? [[String: Any]])
        // The dispatcher opened exactly one in-memory estate in makeDispatcher().
        #expect(hosted.count == 1)
        let entry = try #require(hosted.first)
        #expect((entry["kind"] as? String) == "GLK")
        #expect((entry["backend"] as? String) == "InMemory")
        #expect((entry["mountState"] as? String) == "mounted")
        // estateName is non-empty (set by the manifest); estateUUID is a valid UUID string.
        let estateName = entry["estateName"] as? String
        #expect(estateName != nil)
        let uuidString = try #require(entry["estateUUID"] as? String)
        #expect(UUID(uuidString: uuidString) != nil)
    }
}
