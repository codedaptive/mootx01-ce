import Foundation
import Testing
@testable import MootManager

enum LaneEstateRouteTestSupport {
    static let token = "test-control-token"
    static let headers = ["Authorization": "Bearer \(token)"]
    static let missing = #"{"state":"missingKey","estate":{"id":"estate","name":"Home","schemaVersion":"1.1"},"choices":[{"id":"restore-last-good","title":"Restore","consequence":"Loss","isDestructive":true}]}"#
    static func plan(_ id: String) -> String {
        #"{"state":"migrationRequired","plan":{"id":"\#(id)","estate":{"id":"estate","name":"Home","schemaVersion":"1.1"},"sourceVersion":"1.0","targetVersion":"1.1","expectedEffect":"upgrade"}}"#
    }
    static func makeAPI(_ transport: LaneRouteSeamTransport, laneVerbBegun: @escaping @Sendable () -> Void = {}, daemonService: DaemonServiceManager? = nil) -> (HTTPReadAPI, ManagerLaneClient) {
        let client = ManagerLaneClient(portReader: { 12345 }, transport: transport,
            deriveSaltedPassword: { _, _, _ in Data(repeating: 42, count: 32) },
            randomBytes: { Array(repeating: 7, count: $0) }, laneVerbBegun: laneVerbBegun)
        let manager = MootManager(config: ManagerConfig(storeURL: URL(fileURLWithPath: "/tmp/estate-offers-seam-unused.sqlite")))
        return (HTTPReadAPI(manager: manager, port: 0, controlToken: token, startInstant: Date(timeIntervalSince1970: 0), laneClient: client, daemonService: daemonService), client)
    }
    static func object(_ response: LoopbackHTTPResponse) throws -> NSDictionary {
        try #require(JSONSerialization.jsonObject(with: Data(response.body.utf8)) as? NSDictionary)
    }
    static func calls(_ transport: LaneRouteSeamTransport) async throws -> [NSDictionary] {
        try await transport.recorded().filter { $0.path == "/mcp" }.compactMap {
            let body = try #require(JSONSerialization.jsonObject(with: $0.body) as? NSDictionary)
            return body["method"] as? String == "tools/call" ? body : nil
        }
    }
}
