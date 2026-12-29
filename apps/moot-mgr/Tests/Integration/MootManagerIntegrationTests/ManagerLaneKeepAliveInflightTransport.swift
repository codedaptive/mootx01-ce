import Foundation
import Testing
@testable import MootManager

actor ManagerLaneKeepAliveInflightTransport: ManagerLaneTransport {
    enum Scenario { case automaticRefused, userRefused, queuedAutomatic }
    let parked: AsyncStream<Void>
    private let parkSignal: AsyncStream<Void>.Continuation
    private var gate: CheckedContinuation<Void, Never>?
    private var requests: [ManagerLaneHTTPRequest] = []
    private var starts = 0
    private var tokens = 0
    private var signatures: [String: Data] = [:]
    private var expirePing = false
    private let scenario: Scenario
    private let keys = ManagerLaneSCRAM.keys(saltedPassword: Data(repeating: 42, count: 32))

    init(_ scenario: Scenario) {
        self.scenario = scenario
        (parked, parkSignal) = AsyncStream.makeStream()
    }

    func expire() { expirePing = true }
    func release() { gate?.resume(); gate = nil }
    func recorded() -> [ManagerLaneHTTPRequest] { requests }

    func send(_ request: ManagerLaneHTTPRequest) async throws -> ManagerLaneHTTPResponse {
        requests.append(request)
        switch request.path {
        case "/manager/auth/start":
            starts += 1
            let number = starts
            if number == 2 {
                await withCheckedContinuation { continuation in
                    gate = continuation
                    parkSignal.yield(())
                }
            }
            if number == 3 && scenario == .automaticRefused {
                return response(503, ["error": "busy"])
            }
            let object = try #require(JSONSerialization.jsonObject(with: request.body) as? [String: String])
            let clientFirst = try #require(object["clientFirst"])
            let nonce = String(clientFirst.dropFirst("n,,n=,r=".count))
            let salt = Data(repeating: 7, count: 16)
            let raw = "r=\(nonce)server,s=\(salt.base64EncodedString()),i=600000"
            let first = try ManagerLaneSCRAM.parseServerFirst(raw, clientNonce: nonce)
            let exchange = "exchange-\(number)"
            signatures[exchange] = ManagerLaneSCRAM.clientFinal(keys: keys, clientFirstBare: String(clientFirst.dropFirst(3)), serverFirst: first).serverSignature
            return response(200, ["exchange": exchange, "serverFirst": raw])
        case "/manager/auth/finish":
            let object = try #require(JSONSerialization.jsonObject(with: request.body) as? [String: String])
            let exchange = try #require(object["exchange"])
            if ((scenario == .automaticRefused || scenario == .queuedAutomatic) && exchange == "exchange-2") || (scenario == .userRefused && exchange == "exchange-3") {
                return response(429, ["error": "throttled"], headers: ["Retry-After": "1"])
            }
            tokens += 1
            let signature = try #require(signatures[exchange])
            return response(200, ["serverFinal": "v=\(signature.base64EncodedString())", "token": "session-\(tokens)", "expiresIn": 1800])
        default:
            if expirePing {
                expirePing = false
                return response(401, ["error": "token_invalid"])
            }
            return response(200, ["jsonrpc": "2.0", "id": 1, "result": [:]])
        }
    }

    private func response(_ status: Int, _ body: [String: Any], headers: [String: String] = [:]) -> ManagerLaneHTTPResponse {
        ManagerLaneHTTPResponse(status: status, headers: headers, body: (try? JSONSerialization.data(withJSONObject: body)) ?? Data())
    }
}
