import Foundation
import Testing
@testable import MootManager

actor ManagerLaneKeepAliveTransport: ManagerLaneTransport {
    enum Mode { case success, unauthorized, badSignature, finishThrottle, malformedFinish, startThrottle, startBusy, malformedPing }
    private var mode: Mode = .success
    private var expireNextPing = false
    private var requests: [ManagerLaneHTTPRequest] = []
    private var tokenNumber = 0
    private var signature = Data()
    private let salt = Data(repeating: 7, count: 16)
    private let keys = ManagerLaneSCRAM.keys(saltedPassword: Data(repeating: 42, count: 32))
    func setMode(_ value: Mode) { mode = value }
    func expire() { expireNextPing = true }
    func count() -> Int { requests.count }
    func recorded() -> [ManagerLaneHTTPRequest] { requests }

    func send(_ request: ManagerLaneHTTPRequest) async throws -> ManagerLaneHTTPResponse {
        requests.append(request)
        switch request.path {
        case "/manager/auth/start":
            if mode == .startThrottle { return response(429, ["error": "throttled"], headers: ["Retry-After": "30"]) }
            if mode == .startBusy { return response(503, ["error": "busy"]) }
            let object = try #require(JSONSerialization.jsonObject(with: request.body) as? [String: String])
            let clientFirst = try #require(object["clientFirst"])
            let nonce = String(clientFirst.dropFirst("n,,n=,r=".count))
            let raw = "r=\(nonce)server,s=\(salt.base64EncodedString()),i=600000"
            let first = try ManagerLaneSCRAM.parseServerFirst(raw, clientNonce: nonce)
            signature = ManagerLaneSCRAM.clientFinal(keys: keys, clientFirstBare: String(clientFirst.dropFirst(3)), serverFirst: first).serverSignature
            return response(200, ["exchange": "exchange", "serverFirst": raw])
        case "/manager/auth/finish":
            if mode == .unauthorized { return response(401, ["error": "unauthorized"]) }
            if mode == .finishThrottle { return response(429, ["error": "throttled"], headers: ["Retry-After": "1"]) }
            if mode == .malformedFinish { return response(200, ["unexpected": "body"]) }
            tokenNumber += 1
            let value = mode == .badSignature ? Data(repeating: 0, count: 32) : signature
            return response(200, ["serverFinal": "v=\(value.base64EncodedString())", "token": "session-\(tokenNumber)", "expiresIn": 1800])
        default:
            if expireNextPing {
                expireNextPing = false
                return response(401, ["error": "token_invalid"])
            }
            if mode == .malformedPing { return response(200, ["jsonrpc": "2.0", "id": 1]) }
            return response(200, ["jsonrpc": "2.0", "id": 1, "result": [:]])
        }
    }
    private func response(_ status: Int, _ body: [String: Any], headers: [String: String] = [:]) -> ManagerLaneHTTPResponse {
        ManagerLaneHTTPResponse(status: status, headers: headers, body: (try? JSONSerialization.data(withJSONObject: body)) ?? Data())
    }
}

func keepAliveTestClient(_ transport: ManagerLaneKeepAliveTransport) -> ManagerLaneClient {
    ManagerLaneClient(portReader: { 12345 }, transport: transport,
        deriveSaltedPassword: { _, _, _ in Data(repeating: 42, count: 32) },
        randomBytes: { Array(repeating: 7, count: $0) })
}
