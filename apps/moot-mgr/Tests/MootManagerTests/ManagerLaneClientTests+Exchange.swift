// ManagerLaneClientTests+Exchange.swift
//
// Test file over 150 lines: ManagerLaneClientTests continued, the cases that read
// request and reply bodies (beside the file-private `jsonObject` they use) and the
// held-key reconnect and token cases (small-files rule 4 allows tests to 300).

import CryptoKit
import Foundation
import Testing
@testable import MootManager

private func jsonObject(_ body: Data) throws -> [String: Any] {
    try #require(JSONSerialization.jsonObject(with: body) as? [String: Any])
}

extension ManagerLaneClientTests {
    @Test func finishThrottleStartsNewExchangeOnNextConnect() async throws {
        let lane = FakeManagerLane()
        let nonces = NonceBytes()
        let client = ManagerLaneClient(portReader: { 12345 }, transport: lane,
            deriveSaltedPassword: { _, _, _ in fakeSaltedPassword }, randomBytes: { nonces.bytes($0) })
        await lane.setMode(.finishThrottle)
        #expect(await client.connect(password: "password") == .failed(.throttled(retryAfterSeconds: 7)))
        #expect(await lane.recorded().map(\.path) == ["/manager/auth/start", "/manager/auth/finish"])
        await lane.setMode(.success)
        #expect(await client.connect(password: "password") == .connected)
        let requests = await lane.recorded()
        #expect(requests.map(\.path) == ["/manager/auth/start", "/manager/auth/finish", "/manager/auth/start", "/manager/auth/finish", "/mcp"])
        guard requests.count == 5 else { return }
        let firstStart = try jsonObject(requests[0].body)
        let firstFinish = try jsonObject(requests[1].body)
        let secondStart = try jsonObject(requests[2].body)
        let secondFinish = try jsonObject(requests[3].body)
        let firstNonce = try #require(firstStart["clientFirst"] as? String)
        let secondNonce = try #require(secondStart["clientFirst"] as? String)
        #expect(firstNonce != secondNonce)
        #expect(firstFinish["exchange"] as? String == "exchange-1")
        #expect(secondFinish["exchange"] as? String == "exchange-2")
    }

    @Test func setupAndStatusVerifiesBeforeUsingFreshToken() async throws {
        let lane = FakeManagerLane()
        let client = laneClient(lane)
        #expect(await client.setUp(code: "setup-code", password: "secret-password") == .connected)
        #expect(await client.status() == .connected)
        let requests = await lane.recorded()
        #expect(requests.map(\.path) == ["/manager/setup", "/manager/auth/start", "/manager/auth/finish", "/mcp", "/mcp"])
        let setup = try #require(requests.first)
        let body = try jsonObject(setup.body)
        #expect(Set(body.keys) == Set(["code", "salt", "iterations", "storedKey", "serverKey"]))
        #expect(body["code"] as? String == "setup-code")
        #expect(body["salt"] as? String == "BwcHBwcHBwcHBwcHBwcHBw==")
        #expect(body["iterations"] as? Int == 600_000)
        let keys = ManagerLaneSCRAM.keys(saltedPassword: fakeSaltedPassword)
        #expect(body["storedKey"] as? String == keys.storedKey.base64EncodedString())
        #expect(body["serverKey"] as? String == keys.serverKey.base64EncodedString())
        let text = String(decoding: setup.body, as: UTF8.self)
        #expect(!text.contains("secret-password"))
        #expect(!text.contains(keys.clientKey.base64EncodedString()))
        #expect(!text.contains(fakeSaltedPassword.base64EncodedString()))
        let start = try jsonObject(requests[1].body)
        #expect(Set(start.keys) == Set(["clientFirst"]))
        #expect(start["clientFirst"] as? String == "n,,n=,r=BwcHBwcHBwcHBwcHBwcHBwcH")
        let finish = try jsonObject(requests[2].body)
        #expect(Set(finish.keys) == Set(["exchange", "clientFinal"]))
        #expect(finish["exchange"] as? String == "exchange-1")
        #expect((finish["clientFinal"] as? String)?.hasPrefix("c=biws,r=BwcHBwcHBwcHBwcHBwcHBwcHserver,p=") == true)
        let ping = try jsonObject(requests[3].body)
        #expect(ping["jsonrpc"] as? String == "2.0")
        #expect(ping["id"] as? Int == 1)
        #expect(ping["method"] as? String == "ping")
        #expect(requests[3].headers["Authorization"] == "Bearer session-1")
        let statusRequests = Array(requests.dropFirst(4))
        #expect(statusRequests.map(\.path) == ["/mcp"])
        #expect(statusRequests.last?.headers["Authorization"] == "Bearer session-1")
        #expect(requests.allSatisfy { request in !request.headers.keys.contains { $0.lowercased() == "origin" } })
    }

    @Test func passwordsAreNFCForSetupAndConnect() async throws {
        let passwords = PasswordInputs()
        let canonical = "éabcdefghijk"
        let decomposed = "e\u{301}abcdefghijk"
        let salted = Data(SHA256.hash(data: Data(canonical.utf8)))
        let setupA = FakeManagerLane(saltedPassword: salted)
        let setupB = FakeManagerLane(saltedPassword: salted)
        let connectA = FakeManagerLane(saltedPassword: salted)
        let connectB = FakeManagerLane(saltedPassword: salted)
        let a = laneClient(setupA, derive: { passwords.derive($0, $1, $2) })
        let b = laneClient(setupB, derive: { passwords.derive($0, $1, $2) })
        let c = laneClient(connectA, derive: { passwords.derive($0, $1, $2) })
        let d = laneClient(connectB, derive: { passwords.derive($0, $1, $2) })
        #expect(await a.setUp(code: "code", password: canonical) == .connected)
        #expect(await b.setUp(code: "code", password: decomposed) == .connected)
        #expect(await c.connect(password: canonical) == .connected)
        #expect(await d.connect(password: decomposed) == .connected)
        #expect(passwords.recorded == Array(repeating: Array(canonical.utf8), count: 4))
        let ra = await setupA.recorded()
        let rb = await setupB.recorded()
        let rc = await connectA.recorded()
        let rd = await connectB.recorded()
        let setupBodyA = try jsonObject(ra[0].body)
        let setupBodyB = try jsonObject(rb[0].body)
        #expect(setupBodyA["storedKey"] as? String == setupBodyB["storedKey"] as? String)
        #expect(setupBodyA["serverKey"] as? String == setupBodyB["serverKey"] as? String)
        let finishA = try jsonObject(ra[2].body)
        let finishB = try jsonObject(rb[2].body)
        let finishC = try jsonObject(rc[1].body)
        let finishD = try jsonObject(rd[1].body)
        #expect(finishA["clientFinal"] as? String == finishB["clientFinal"] as? String)
        #expect(finishC["clientFinal"] as? String == finishD["clientFinal"] as? String)
    }

    @Test func refusedPasswordIsNotHeld() async {
        let lane = FakeManagerLane()
        await lane.setMode(.unauthorized)
        let client = laneClient(lane)
        #expect(await client.connect(password: "wrong") == .failed(.passwordWrong))
        #expect(await lane.recorded().map(\.path) == ["/manager/auth/start", "/manager/auth/finish"])
        #expect(await client.status() == .needsPassword)
        #expect(await lane.recorded().count == 2)
    }

    @Test func reconnectAfterTransportFailureUsesHeldKeys() async {
        let lane = FakeManagerLane()
        let client = laneClient(lane)
        #expect(await client.connect(password: "password") == .connected)
        await lane.setMode(.unreachable)
        #expect(await client.status() == .failed(.unreachable))
        #expect(Array(await lane.recorded().dropFirst(3)).map(\.path) == ["/mcp"])
        await lane.setMode(.success)
        #expect(await client.status() == .connected)
        let requests = Array(await lane.recorded().dropFirst(4))
        #expect(requests.map(\.path) == ["/manager/auth/start", "/manager/auth/finish", "/mcp"])
        #expect(requests.last?.headers["Authorization"] == "Bearer session-2")
    }

    @Test func statusVerifiesBeforeSendingFreshToken() async {
        let lane = FakeManagerLane()
        let client = laneClient(lane)
        #expect(await client.connect(password: "password") == .connected)
        #expect(await client.status() == .connected)
        let requests = Array(await lane.recorded().dropFirst(3))
        #expect(requests.map(\.path) == ["/mcp"])
        #expect(requests.last?.headers["Authorization"] == "Bearer session-1")
    }

    @Test func invalidTokenAfterVerifiedExchangeDoesNotRetryAndKeepsKeys() async {
        let lane = FakeManagerLane()
        let client = laneClient(lane)
        #expect(await client.connect(password: "password") == .connected)
        await lane.setMode(.tokenInvalid)
        #expect(await client.status() == .failed(.refused(status: 401, code: "token_invalid")))
        let requests = Array(await lane.recorded().dropFirst(3))
        #expect(requests.map(\.path) == ["/mcp", "/manager/auth/start", "/manager/auth/finish", "/mcp"])
        #expect(requests.first?.headers["Authorization"] == "Bearer session-1")
        #expect(requests.last?.headers["Authorization"] == "Bearer session-2")
        await lane.setMode(.success)
        #expect(await client.status() == .connected)
    }

    @Test func requiredTokenAfterVerifiedExchangeDoesNotRetryAndKeepsKeys() async {
        let lane = FakeManagerLane()
        let client = laneClient(lane)
        #expect(await client.connect(password: "password") == .connected)
        await lane.setMode(.tokenRequired)
        #expect(await client.status() == .failed(.refused(status: 401, code: "token_required")))
        let requests = Array(await lane.recorded().dropFirst(3))
        #expect(requests.map(\.path) == ["/mcp"])
        #expect(requests.last?.headers["Authorization"] == "Bearer session-1")
        await lane.setMode(.success)
        #expect(await client.status() == .connected)
        let recovery = Array(await lane.recorded().dropFirst(4))
        #expect(recovery.map(\.path) == ["/manager/auth/start", "/manager/auth/finish", "/mcp"])
        #expect(recovery.last?.headers["Authorization"] == "Bearer session-2")
    }

    @Test func routeMapsStatesAndNeverEchoesPassword() async throws {
        let lane = FakeManagerLane()
        let client = laneClient(lane)
        let status = await HTTPReadAPI.applyLaneControl(path: "/api/control/lane/status", body: Data(), client: client)
        let statusJSON = try jsonObject(status.json)
        #expect(status.ok)
        #expect(statusJSON["ok"] as? Bool == true)
        #expect(statusJSON["state"] as? String == "needs_password")
        #expect(statusJSON["error"] == nil)
        let connected = await HTTPReadAPI.applyLaneControl(path: "/api/control/lane/connect", body: Data(#"{"password":"secret-password"}"#.utf8), client: client)
        let connectedJSON = try jsonObject(connected.json)
        #expect(connected.ok)
        #expect(connectedJSON["ok"] as? Bool == true)
        #expect(connectedJSON["state"] as? String == "connected")
        #expect(connectedJSON["error"] == nil)
        #expect(!String(decoding: connected.json, as: UTF8.self).contains("secret-password"))
        await lane.setMode(.throttled)
        let refused = await HTTPReadAPI.applyLaneControl(path: "/api/control/lane/connect", body: Data(#"{"password":"secret-password"}"#.utf8), client: client)
        let refusedJSON = try jsonObject(refused.json)
        #expect(!refused.ok)
        #expect(refusedJSON["ok"] as? Bool == false)
        #expect(refusedJSON["state"] as? String == "refused")
        #expect(refusedJSON["error"] as? String == "throttled")
        #expect(refusedJSON["retryAfterSeconds"] as? Int == 30)
        #expect(!String(decoding: refused.json, as: UTF8.self).contains("secret-password"))
        await lane.setMode(.busy)
        let busy = await HTTPReadAPI.applyLaneControl(path: "/api/control/lane/status", body: Data(), client: client)
        let busyJSON = try jsonObject(busy.json)
        #expect(!busy.ok)
        #expect(busyJSON["state"] as? String == "refused")
        #expect(busyJSON["error"] as? String == "busy")
        #expect(busyJSON["retryAfterSeconds"] as? Int == 1)
        let malformed = await HTTPReadAPI.applyLaneControl(path: "/api/control/lane/setup", body: Data(#"{"code":"setup-code"}"#.utf8), client: client)
        let malformedJSON = try jsonObject(malformed.json)
        #expect(!malformed.ok)
        #expect(malformedJSON["state"] as? String == "refused")
        #expect(malformedJSON["error"] as? String == "invalid_request")
        #expect(!String(decoding: malformed.json, as: UTF8.self).contains("setup-code"))
    }
}
