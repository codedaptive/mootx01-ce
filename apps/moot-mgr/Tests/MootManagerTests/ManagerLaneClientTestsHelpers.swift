// ManagerLaneClientTestsHelpers.swift
//
// The fake manager lane and the recorders ManagerLaneClientTests and
// ManagerLaneClientTests+Exchange.swift share.

import CryptoKit
import Foundation
import Testing
@testable import MootManager

let fakeSalt = Data(repeating: 7, count: 16)
let fakeSaltedPassword = Data(repeating: 42, count: 32)

final class PortReads: @unchecked Sendable {
    private let lock = NSLock()
    private var value = 0
    func read() -> UInt16? {
        lock.lock()
        defer { lock.unlock() }
        value += 1
        return 12345
    }
    var count: Int {
        lock.lock()
        defer { lock.unlock() }
        return value
    }
}

final class PasswordInputs: @unchecked Sendable {
    private let lock = NSLock()
    private var values: [[UInt8]] = []
    func derive(_ password: String, _ salt: Data, _ iterations: Int) -> Data? {
        lock.lock()
        defer { lock.unlock() }
        values.append(Array(password.utf8))
        return Data(SHA256.hash(data: Data(password.utf8)))
    }
    var recorded: [[UInt8]] {
        lock.lock()
        defer { lock.unlock() }
        return values
    }
}

final class NonceBytes: @unchecked Sendable {
    private let lock = NSLock()
    private var next: UInt8 = 0
    func bytes(_ count: Int) -> [UInt8] {
        lock.lock()
        defer { lock.unlock() }
        next += 1
        return Array(repeating: next, count: count)
    }
}

actor FakeManagerLane: ManagerLaneTransport {
    enum Mode: Equatable {
        case success, unreachable, unauthorized, weak, badSignature, throttled, stale, busy, tokenInvalid, tokenRequired
        case pingUnreachable, pingUnavailable, finishUnreachable, finishThrottle, setupRefused, tooLarge
        case startRefusal(Int, String)
    }
    enum Failure: Error { case disconnected, malformedRequest }
    private var mode: Mode = .success
    private var requests: [ManagerLaneHTTPRequest] = []
    private var expectedSignature = Data()
    private var tokenNumber = 0
    private var startNumber = 0
    private var expireNextPing = false
    private let keys: ManagerLaneKeys

    init(saltedPassword: Data = fakeSaltedPassword) {
        keys = ManagerLaneSCRAM.keys(saltedPassword: saltedPassword)
    }
    func setMode(_ mode: Mode, expire: Bool = false) { self.mode = mode; expireNextPing = expire }
    func recorded() -> [ManagerLaneHTTPRequest] { requests }

    func send(_ request: ManagerLaneHTTPRequest) async throws -> ManagerLaneHTTPResponse {
        requests.append(request)
        if request.path == "/mcp", expireNextPing {
            expireNextPing = false
            return response(401, ["error": "token_invalid"])
        }
        if mode == .unreachable { throw Failure.disconnected }
        if mode == .tooLarge { throw ManagerLaneReplyCap.TooLarge() }
        if mode == .throttled { return response(429, ["error": "throttled"], headers: ["Retry-After": "30"]) }
        if mode == .busy { return response(503, ["error": "busy"], headers: ["Retry-After": "1"]) }
        switch request.path {
        case "/manager/setup":
            if mode == .setupRefused { return response(403, ["error": "setup_refused"]) }
            return ManagerLaneHTTPResponse(status: 204, headers: [:], body: Data())
        case "/manager/auth/start":
            if case let .startRefusal(status, code) = mode { return response(status, ["error": code]) }
            startNumber += 1
            guard let object = try JSONSerialization.jsonObject(with: request.body) as? [String: Any],
                  let clientFirst = object["clientFirst"] as? String,
                  clientFirst.hasPrefix("n,,n=,r=") else { throw Failure.malformedRequest }
            let bare = String(clientFirst.dropFirst(3))
            let nonce = String(clientFirst.dropFirst("n,,n=,r=".count))
            let salt = mode == .stale ? Data(repeating: 8, count: 16) : fakeSalt
            let iterations = mode == .weak ? 4096 : 600_000
            let raw = "r=\(nonce)server,s=\(salt.base64EncodedString()),i=\(iterations)"
            let first = try ManagerLaneSCRAM.parseServerFirst(raw, clientNonce: nonce)
            expectedSignature = ManagerLaneSCRAM.clientFinal(keys: keys, clientFirstBare: bare, serverFirst: first).serverSignature
            return response(200, ["exchange": "exchange-\(startNumber)", "serverFirst": raw])
        case "/manager/auth/finish":
            if mode == .finishUnreachable { throw Failure.disconnected }
            if mode == .finishThrottle {
                return response(429, ["error": "throttled"], headers: ["Retry-After": "7"])
            }
            if mode == .unauthorized { return response(401, ["error": "unauthorized"]) }
            let signature = mode == .badSignature ? Data(repeating: 0, count: 32) : expectedSignature
            tokenNumber += 1
            return response(200, ["serverFinal": "v=\(signature.base64EncodedString())", "token": "session-\(tokenNumber)", "expiresIn": 1800])
        case "/mcp":
            if mode == .pingUnreachable { throw Failure.disconnected }
            if mode == .pingUnavailable { return response(503, ["error": "unavailable"]) }
            if mode == .tokenInvalid { return response(401, ["error": "token_invalid"]) }
            if mode == .tokenRequired { return response(401, ["error": "token_required"]) }
            return response(200, ["jsonrpc": "2.0", "id": 1, "result": [:]])
        default:
            throw Failure.malformedRequest
        }
    }

    private func response(_ status: Int, _ body: [String: Any], headers: [String: String] = [:]) -> ManagerLaneHTTPResponse {
        let data = (try? JSONSerialization.data(withJSONObject: body)) ?? Data()
        return ManagerLaneHTTPResponse(status: status, headers: headers, body: data)
    }
}

func laneClient(
    _ lane: FakeManagerLane,
    portReader: @escaping @Sendable () -> UInt16? = { 12345 },
    derive: @escaping @Sendable (String, Data, Int) -> Data? = { _, _, _ in fakeSaltedPassword }
) -> ManagerLaneClient {
    ManagerLaneClient(portReader: portReader, transport: lane, deriveSaltedPassword: derive, randomBytes: { count in Array(repeating: 7, count: count) })
}
