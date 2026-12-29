import Foundation
import Testing
@testable import MootManager

actor ManagerLaneCallTransport: ManagerLaneTransport {
    enum Answer: Sendable {
        case response(Int, String, [String: String] = [:])
        case tooLarge
        case disconnected
    }
    enum Failure: Error { case disconnected }

    private let authentication = ManagerLaneClientTokenTransport()
    private var answers: [Answer] = []
    private var requests: [ManagerLaneHTTPRequest] = []

    func enqueue(_ values: [Answer]) { answers.append(contentsOf: values) }
    func setMode(_ mode: ManagerLaneClientTokenTransport.Mode) async { await authentication.setMode(mode) }
    func expirePing() async { await authentication.expire() }
    func recorded() -> [ManagerLaneHTTPRequest] { requests }

    func send(_ request: ManagerLaneHTTPRequest) async throws -> ManagerLaneHTTPResponse {
        requests.append(request)
        if request.path != "/mcp" { return try await authentication.send(request) }
        let object = try #require(JSONSerialization.jsonObject(with: request.body) as? [String: Any])
        if object["method"] as? String == "ping" { return try await authentication.send(request) }
        let answer = answers.isEmpty ? .response(200, #"{"jsonrpc":"2.0","id":1,"result":{"hosted":[]}}"#) : answers.removeFirst()
        switch answer {
        case let .response(status, body, headers):
            return ManagerLaneHTTPResponse(status: status, headers: headers, body: Data(body.utf8))
        case .tooLarge: throw ManagerLaneReplyCap.TooLarge()
        case .disconnected: throw Failure.disconnected
        }
    }
}

final class ManagerLaneCallPort: @unchecked Sendable {
    private let lock = NSLock()
    private var value: UInt16? = 12345
    private var count = 0
    func read() -> UInt16? {
        lock.lock(); defer { lock.unlock() }
        count += 1
        return value
    }
    func set(_ port: UInt16?) { lock.lock(); defer { lock.unlock() }; value = port }
    func reads() -> Int { lock.lock(); defer { lock.unlock() }; return count }
}

func callTestClient(_ lane: ManagerLaneCallTransport, port: ManagerLaneCallPort = ManagerLaneCallPort()) -> ManagerLaneClient {
    ManagerLaneClient(portReader: { port.read() }, transport: lane,
        deriveSaltedPassword: { _, _, _ in Data(repeating: 42, count: 32) },
        randomBytes: { Array(repeating: 7, count: $0) })
}
