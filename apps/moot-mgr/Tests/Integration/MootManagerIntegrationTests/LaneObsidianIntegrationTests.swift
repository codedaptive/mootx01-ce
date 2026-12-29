import Foundation
import Testing
@testable import MootManager

@Suite struct LaneObsidianIntegrationTests {
    private let routes = [("GET", "/api/lane/obsidian"), ("GET", "/api/lane/obsidian/authorization"), ("POST", "/api/lane/obsidian/select-vault"), ("POST", "/api/lane/obsidian/enable"), ("POST", "/api/lane/obsidian/disable"), ("POST", "/api/lane/obsidian/retry")]

    @Test func authorizationOriginAndBadBodiesNeverCall() async throws {
        let transport = LaneRouteSeamTransport()
        let (api, client) = LaneEstateRouteTestSupport.makeAPI(transport)
        #expect(await client.connect(password: "password") == .connected)
        try await api.start()
        defer { Task { await api.stop() } }
        for (method, path) in routes {
            #expect(try await loopbackHTTP(port: api.boundPort(), method: method, path: path).status == 401)
            let foreign = try await loopbackHTTP(port: api.boundPort(), method: method, path: path, headers: ["Authorization":"Bearer \(LaneEstateRouteTestSupport.token)", "Origin":"https://evil.example"])
            #expect(foreign.status == 403)
            if method == "POST" {
                let bad = try await loopbackHTTP(port: api.boundPort(), method: method, path: path, headers: LaneEstateRouteTestSupport.headers, body: Data(#"{"extra":"x"}"#.utf8))
                #expect(bad.status == 400)
                #expect(try LaneEstateRouteTestSupport.object(bad) == ["error":"invalid_request"] as NSDictionary)
            }
        }
        #expect(try await LaneEstateRouteTestSupport.calls(transport).isEmpty)
    }

    @Test func acceptedRoutesCallTheirToolsAndDropVaultPath() async throws {
        let folder = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: folder) }
        let cases = [("GET", "/api/lane/obsidian/authorization", "moot_community_obsidian_authorization", #"{"state":"valid","displayName":"Vault","vaultURL":"/private/vault"}"#), ("POST", "/api/lane/obsidian/select-vault", "moot_community_obsidian_select_vault", "{}"), ("POST", "/api/lane/obsidian/enable", "moot_community_obsidian_enable", "{}"), ("POST", "/api/lane/obsidian/disable", "moot_community_obsidian_disable", "{}"), ("POST", "/api/lane/obsidian/retry", "moot_community_obsidian_retry", "{}")]
        for (method, path, name, state) in cases {
            let transport = LaneRouteSeamTransport()
            let (api, client) = LaneEstateRouteTestSupport.makeAPI(transport)
            #expect(await client.connect(password: "password") == .connected)
            await transport.setAnswer(.communityResult(state: state))
            try await api.start()
            let body = path.hasSuffix("select-vault") ? try JSONSerialization.data(withJSONObject: ["path":folder.path]) : Data("{}".utf8)
            let response = try await loopbackHTTP(port: api.boundPort(), method: method, path: path, headers: LaneEstateRouteTestSupport.headers, body: body)
            #expect(response.status == 200)
            #expect(!response.body.contains(folder.path))
            #expect(!response.body.contains("/private/vault"))
            let calls = try await LaneEstateRouteTestSupport.calls(transport)
            #expect(calls.count == 1)
            let params = try #require(calls.last?["params"] as? NSDictionary)
            #expect(params["name"] as? String == name)
            let arguments = try #require(params["arguments"] as? NSDictionary)
            if path.hasSuffix("select-vault") {
                #expect(Set(arguments.allKeys.compactMap { $0 as? String }) == ["bookmark", "displayName"])
                #expect(arguments["displayName"] as? String == folder.lastPathComponent)
                let encoded = try #require(arguments["bookmark"] as? String)
                #expect(Data(base64Encoded: encoded)?.isEmpty == false)
                #expect(!encoded.contains(folder.path))
            } else {
                #expect(arguments == [:] as NSDictionary)
            }
            await api.stop()
        }
    }

    @Test func invalidPathIsNotEchoedOrSent() async throws {
        let transport = LaneRouteSeamTransport()
        let (api, client) = LaneEstateRouteTestSupport.makeAPI(transport)
        #expect(await client.connect(password: "password") == .connected)
        try await api.start()
        defer { Task { await api.stop() } }
        let response = try await loopbackHTTP(port: api.boundPort(), method: "POST", path: "/api/lane/obsidian/select-vault", headers: LaneEstateRouteTestSupport.headers, body: Data(#"{"path":"relative-secret-vault"}"#.utf8))
        #expect(response.status == 400)
        #expect(try LaneEstateRouteTestSupport.object(response) == ["error":"invalid_path"] as NSDictionary)
        #expect(!response.body.contains("relative-secret-vault"))
        #expect(try await LaneEstateRouteTestSupport.calls(transport).isEmpty)
    }
}
