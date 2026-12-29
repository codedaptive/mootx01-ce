import Foundation
import Testing
@testable import MootManager

actor ManagerLaneClientTokenTransport: ManagerLaneTransport {
    enum Mode {
        case normal, badSignature, finishThrottle, malformedFinish, unauthorized, startThrottle, startBusy
        case pingUnavailable, invalidFreshPing, pingNonJSON, pingMissingResult, pingServerError
        case pingDisconnected, pingBusy, pingThrottle, pingTokenRequired, pingOversized
    }
    enum Failure: Error { case disconnected }
    let suspended: AsyncStream<Void>
    private let signal: AsyncStream<Void>.Continuation
    private var pending: CheckedContinuation<Void, Never>?
    private var holdPing = false
    private var heldPingInvalid = true
    private var holdFinish = false
    private var holdStaleStart = false
    private var blockedPort: UInt16?
    private var expirePing = false
    private var mode: Mode = .normal
    private var salt = Data(repeating: 7, count: 16)
    private var signature = Data()
    private var number = 0
    private var requests: [ManagerLaneHTTPRequest] = []
    private let keys = ManagerLaneSCRAM.keys(saltedPassword: Data(repeating: 42, count: 32))

    init() { (suspended, signal) = AsyncStream.makeStream() }
    func setMode(_ value: Mode) { mode = value }
    func expire() { expirePing = true }
    func suspendNextPing(invalid: Bool = true) { holdPing = true; heldPingInvalid = invalid }
    func suspendNextFinish() { holdFinish = true }
    func suspendStaleStart() { holdStaleStart = true }
    func blockPort(_ port: UInt16?) { blockedPort = port }
    func changeSalt() { salt = Data(repeating: 8, count: 16) }
    func release() { pending?.resume(); pending = nil }
    func recorded() -> [ManagerLaneHTTPRequest] { requests }

    func send(_ request: ManagerLaneHTTPRequest) async throws -> ManagerLaneHTTPResponse {
        requests.append(request)
        if request.port == blockedPort { throw Failure.disconnected }
        switch request.path {
        case "/manager/setup":
            return ManagerLaneHTTPResponse(status: 204, headers: [:], body: Data())
        case "/manager/auth/start":
            if mode == .startThrottle { return response(429, ["error": "throttled"], ["Retry-After": "30"]) }
            if mode == .startBusy { return response(503, ["error": "busy"]) }
            let object = try #require(JSONSerialization.jsonObject(with: request.body) as? [String: String])
            let first = try #require(object["clientFirst"])
            let nonce = String(first.dropFirst("n,,n=,r=".count))
            let stale = holdStaleStart
            if stale {
                holdStaleStart = false
                await withCheckedContinuation { continuation in
                    pending = continuation
                    signal.yield(())
                }
            }
            let responseSalt = stale ? Data(repeating: 8, count: 16) : salt
            let raw = "r=\(nonce)server,s=\(responseSalt.base64EncodedString()),i=600000"
            let parsed = try ManagerLaneSCRAM.parseServerFirst(raw, clientNonce: nonce)
            signature = ManagerLaneSCRAM.clientFinal(keys: keys, clientFirstBare: String(first.dropFirst(3)), serverFirst: parsed).serverSignature
            return response(200, ["exchange": "exchange", "serverFirst": raw])
        case "/manager/auth/finish":
            if holdFinish {
                holdFinish = false
                await withCheckedContinuation { continuation in
                    pending = continuation
                    signal.yield(())
                }
            }
            if mode == .finishThrottle { return response(429, ["error": "throttled"], ["Retry-After": "1"]) }
            if mode == .malformedFinish { return response(200, ["unexpected": "body"]) }
            if mode == .unauthorized { return response(401, ["error": "unauthorized"]) }
            number += 1
            let value = mode == .badSignature ? Data(repeating: 0, count: 32) : signature
            return response(200, ["serverFinal": "v=\(value.base64EncodedString())", "token": "token-\(number)", "expiresIn": 1800])
        default:
            if holdPing {
                holdPing = false
                let invalid = heldPingInvalid
                let heldMode = mode
                await withCheckedContinuation { continuation in
                    pending = continuation
                    signal.yield(())
                }
                if invalid { return response(401, ["error": "token_invalid"]) }
                if heldMode == .pingUnavailable { return response(503, ["error": "unavailable"]) }
                return response(200, ["jsonrpc": "2.0", "id": 1, "result": [:]])
            }
            if expirePing {
                expirePing = false
                return response(401, ["error": "token_invalid"])
            }
            if mode == .pingUnavailable { return response(503, ["error": "unavailable"]) }
            if mode == .pingNonJSON { return ManagerLaneHTTPResponse(status: 200, headers: [:], body: Data("not json".utf8)) }
            if mode == .pingMissingResult { return response(200, ["jsonrpc": "2.0", "id": 1]) }
            if mode == .pingServerError { return response(500, ["error": "failure"]) }
            if mode == .pingDisconnected { throw Failure.disconnected }
            if mode == .pingBusy { return response(503, ["error": "busy"], ["Retry-After": "1"]) }
            if mode == .pingThrottle { return response(429, ["error": "throttled"], ["Retry-After": "30"]) }
            if mode == .pingTokenRequired { return response(401, ["error": "token_required"]) }
            if mode == .pingOversized { throw ManagerLaneReplyCap.TooLarge() }
            if mode == .invalidFreshPing { return response(401, ["error": "token_invalid"]) }
            return response(200, ["jsonrpc": "2.0", "id": 1, "result": [:]])
        }
    }
    private func response(_ status: Int, _ body: [String: Any], _ headers: [String: String] = [:]) -> ManagerLaneHTTPResponse {
        ManagerLaneHTTPResponse(status: status, headers: headers, body: (try? JSONSerialization.data(withJSONObject: body)) ?? Data())
    }
}

func tokenTestClient(_ lane: ManagerLaneClientTokenTransport) -> ManagerLaneClient {
    ManagerLaneClient(portReader: { 12345 }, transport: lane,
        deriveSaltedPassword: { _, _, _ in Data(repeating: 42, count: 32) },
        randomBytes: { Array(repeating: 7, count: $0) })
}
