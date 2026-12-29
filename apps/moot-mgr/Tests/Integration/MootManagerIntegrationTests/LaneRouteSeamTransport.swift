import Foundation
import Testing
@testable import MootManager

actor LaneRouteSeamTransport: ManagerLaneTransport {
    enum Answer: Equatable {
        case listing, notInScope, malformed, throttled
        case toolResult(data: String, reply: String)
        case communityResult(state: String?)
        case toolRefusal(code: String, message: String)
        case rpcError(code: Int)
    }
    private let authentication = ManagerLaneKeepAliveTransport()
    private var requests: [ManagerLaneHTTPRequest] = []
    private var answer: Answer = .listing
    private var shouldHoldNext = false
    private var held: CheckedContinuation<Void, Never>?
    let parked: AsyncStream<Void>
    private let parkedContinuation: AsyncStream<Void>.Continuation

    init() {
        (parked, parkedContinuation) = AsyncStream<Void>.makeStream()
    }

    func setAnswer(_ value: Answer) { answer = value }
    func recorded() -> [ManagerLaneHTTPRequest] { requests }
    func holdNextToolCall() { shouldHoldNext = true }
    func releaseHeldCall() { held?.resume(); held = nil }

    func send(_ request: ManagerLaneHTTPRequest) async throws -> ManagerLaneHTTPResponse {
        requests.append(request)
        if request.path != "/mcp" { return try await authentication.send(request) }
        let object = try #require(JSONSerialization.jsonObject(with: request.body) as? [String: Any])
        if object["method"] as? String == "ping" { return try await authentication.send(request) }
        let selected = answer
        if object["method"] as? String == "tools/call", shouldHoldNext {
            shouldHoldNext = false
            await withCheckedContinuation { continuation in
                held = continuation
                parkedContinuation.yield(())
            }
        }
        switch selected {
        case .listing:
            return ManagerLaneHTTPResponse(status: 200, headers: [:], body: Data(#"{"jsonrpc":"2.0","id":1,"result":{"hosted":[{"estateUUID":"estate-1","estateName":"Home","kind":"personal","backend":"sqlite","mountState":"mounted","dutyState":"running"},{"estateUUID":"estate-2","estateName":"Work","kind":"shared","backend":"postgres","mountState":"frozen","dutyState":"stopped"}]}}"#.utf8))
        case .notInScope:
            return ManagerLaneHTTPResponse(status: 403, headers: [:], body: Data(#"{"error":"not_in_scope"}"#.utf8))
        case .malformed:
            return ManagerLaneHTTPResponse(status: 200, headers: [:], body: Data(#"{"jsonrpc":"2.0","id":1,"result":{"hosted":[{}]}}"#.utf8))
        case .throttled:
            return ManagerLaneHTTPResponse(status: 429, headers: ["Retry-After": "30"], body: Data(#"{"error":"throttled"}"#.utf8))
        case let .toolResult(data, reply):
            let fields = try JSONSerialization.jsonObject(with: Data(data.utf8))
            let body = try JSONSerialization.data(withJSONObject: ["jsonrpc": "2.0", "id": 1, "result": ["structuredContent": ["data": fields], "content": [["type": "text", "text": reply]]]])
            return ManagerLaneHTTPResponse(status: 200, headers: [:], body: body)
        case let .communityResult(state):
            var result: [String: Any] = ["content": [["type": "text", "text": "done"]]]
            if let state { result["structuredContent"] = try JSONSerialization.jsonObject(with: Data(state.utf8)) }
            let body = try JSONSerialization.data(withJSONObject: ["jsonrpc": "2.0", "id": 1, "result": result])
            return ManagerLaneHTTPResponse(status: 200, headers: [:], body: body)
        case let .toolRefusal(code, message):
            let body = try JSONSerialization.data(withJSONObject: ["jsonrpc": "2.0", "id": 1, "result": ["isError": true, "structuredContent": ["error": ["code": code, "message": message]]]])
            return ManagerLaneHTTPResponse(status: 200, headers: [:], body: body)
        case let .rpcError(code):
            let body = try JSONSerialization.data(withJSONObject: ["jsonrpc": "2.0", "id": 1, "error": ["code": code, "message": "private daemon message"]])
            return ManagerLaneHTTPResponse(status: 200, headers: [:], body: body)
        }
    }
}
