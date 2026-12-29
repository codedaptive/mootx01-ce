import AriaMCP
import Foundation
@_spi(Testing) import GeniusLocusKit
import Mootx01TestSupport
import ServingLib
import Testing
@testable import MootCommunityDaemon

extension CommunityResidentManagerLaneTests {
    @Test(arguments: [("moot_community_probe", true), ("moot_dream", false)])
    func managerLaneUsesEstateForegroundGate(name: String, enters: Bool) async throws {
        let root = FileManager.default.temporaryDirectory
            .appendingPathComponent("resident-manager-foreground-\(UUID())", isDirectory: true)
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: false)
        defer {
            do { try FileManager.default.removeItem(at: root) }
            catch { Issue.record("Could not remove manager lane fixture: \(error)") }
        }
        try await EstateCatalog.$scopedConfigurationDirectory.withValue(root) {
            let kit = GeniusLocusKit()
            let log = ResidentManagerGateLog()
            let dispatcher = ARIA_MCPDispatcher(
                info: .init(name: "resident-manager-foreground-test", version: "1.1.0"),
                communityHandler: ResidentManagerGateHandler(gate: kit.foregroundGate, log: log))
            let gate = ManagerLaneGate(store: InMemoryManagerLaneVerifierStore(), iterations: 1,
                                       randomBytes: { Array(repeating: 1, count: $0) })
            let token = try await ManagerLaneDeadlineClient.sessionToken(gate)
            let listener = try #require(await CommunityResidentMain.startManagerLane(
                gate: gate, dispatcher: dispatcher, firstPartyAuth: managerLaneTestAuthenticator(),
                estateKit: kit, roster: [], writeUnavailableLine: { Issue.record("\($0)") }))
            do {
                let text = try String(contentsOf: root.appendingPathComponent("manager-lane.port"), encoding: .utf8)
                let port = try #require(UInt16(text.trimmingCharacters(in: .newlines)))
                let url = try #require(URL(string: "http://127.0.0.1:\(port)/mcp"))
                var request = URLRequest(url: url)
                request.httpMethod = "POST"
                request.setValue("application/json", forHTTPHeaderField: "Content-Type")
                request.setValue("Bearer \(token)", forHTTPHeaderField: "Authorization")
                request.httpBody = try JSONSerialization.data(withJSONObject: [
                    "jsonrpc": "2.0", "id": 1, "method": "tools/call",
                    "params": ["name": name, "arguments": [:]],
                ])
                let configuration = URLSessionConfiguration.ephemeral
                configuration.connectionProxyDictionary = [:]
                let session = URLSession(configuration: configuration)
                defer { session.invalidateAndCancel() }
                let before = Date()
                let (data, response) = try await session.data(for: request)
                let after = Date()
                let http = try #require(response as? HTTPURLResponse)
                let json = try #require(JSONSerialization.jsonObject(with: data) as? [String: Any])
                #expect(!kit.foregroundGate.isBusy)
                if enters {
                    #expect(http.statusCode == 200)
                    #expect(json["result"] != nil)
                    #expect(await log.observations == [true])
                    let leftAt = try #require(kit.foregroundGate.lastLeftAt)
                    #expect(leftAt >= before && leftAt <= after)
                } else {
                    #expect(http.statusCode == 403)
                    #expect(json["error"] as? String == "not_in_scope")
                    #expect(await log.observations.isEmpty)
                    #expect(kit.foregroundGate.lastLeftAt == nil)
                }
            } catch {
                await listener.stop()
                throw error
            }
            await listener.stop()
        }
    }
}

private actor ResidentManagerGateLog {
    private(set) var observations: [Bool] = []
    func record(_ busy: Bool) { observations.append(busy) }
}

private struct ResidentManagerGateHandler: CommunityToolHandler {
    let gate: ForegroundGate
    let log: ResidentManagerGateLog
    func isCommunityTool(_ name: String) -> Bool { name == "moot_community_probe" }
    var communityToolList: [ProjectedTool] { [] }
    func dispatch(name: String, arguments: JSONValue, recallPolicy: FirstPartyRecallPolicy) async throws -> JSONValue {
        await log.record(gate.isBusy)
        return .object([:])
    }
}
