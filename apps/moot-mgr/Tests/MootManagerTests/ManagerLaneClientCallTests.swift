// ManagerLaneClientCallTests.swift
//
// Test file over 150 lines: one suite, kept whole (small-files rule 4 allows tests to 300).

import Foundation
import Testing
@testable import MootManager
@testable import MootManagerTestSupport

@Suite struct ManagerLaneClientCallTests {
    private let invalid = ManagerLaneCallTransport.Answer.response(401, #"{"error":"token_invalid"}"#)
    private let paths = ["/mcp", "/manager/auth/start", "/manager/auth/finish", "/mcp"]

    private func expectHosted(_ result: Result<Data, ManagerLaneCallError>) throws {
        let data = try result.get()
        let object = try #require(JSONSerialization.jsonObject(with: data) as? [String: [String]])
        #expect(object == ["hosted": []])
    }

    @Test func heldTokenIsReused() async throws {
        let lane = ManagerLaneCallTransport()
        let client = callTestClient(lane)
        #expect(await client.connect(password: "password") == .connected)
        let count = await lane.recorded().count
        try expectHosted(await client.call(method: "hosted"))
        let requests = await lane.recorded().dropFirst(count)
        #expect(requests.map(\.path) == ["/mcp"])
        #expect(requests.map { $0.headers["Authorization"] } == ["Bearer token-1"])
    }

    @Test func missingTokenRunsOneExchangeThenCall() async throws {
        let lane = ManagerLaneCallTransport()
        let client = callTestClient(lane)
        #expect(await client.connect(password: "password") == .connected)
        await lane.setMode(.pingServerError)
        #expect(await client.status() == .failed(.refused(status: 500, code: "failure")))
        await lane.setMode(.normal)
        let count = await lane.recorded().count
        try expectHosted(await client.call(method: "hosted"))
        let requests = await lane.recorded().dropFirst(count)
        #expect(requests.map(\.path) == ["/manager/auth/start", "/manager/auth/finish", "/mcp"])
        #expect(requests.map { $0.headers["Authorization"] } == [nil, nil, "Bearer token-2"])
    }

    @Test func invalidHeldTokenRetriesOnceWithNewToken() async throws {
        let lane = ManagerLaneCallTransport()
        let client = callTestClient(lane)
        #expect(await client.connect(password: "password") == .connected)
        await lane.enqueue([invalid])
        let count = await lane.recorded().count
        try expectHosted(await client.call(method: "hosted"))
        let requests = await lane.recorded().dropFirst(count)
        #expect(requests.map(\.path) == paths)
        #expect(requests.map { $0.headers["Authorization"] } == ["Bearer token-1", nil, nil, "Bearer token-2"])
    }

    @Test func invalidRetryDoesNotExchangeTwice() async {
        let lane = ManagerLaneCallTransport()
        let client = callTestClient(lane)
        #expect(await client.connect(password: "password") == .connected)
        await lane.enqueue([invalid, invalid])
        let count = await lane.recorded().count
        #expect(await client.call(method: "hosted") == .failure(.lane(.refused(status: 401, code: "token_invalid"))))
        let requests = await lane.recorded().dropFirst(count)
        #expect(requests.map(\.path) == paths)
        #expect(requests.map { $0.headers["Authorization"] } == ["Bearer token-1", nil, nil, "Bearer token-2"])
    }

    @Test func invalidFreshTokenDoesNotExchangeTwice() async {
        let lane = ManagerLaneCallTransport()
        let client = callTestClient(lane)
        #expect(await client.connect(password: "password") == .connected)
        await lane.setMode(.pingServerError)
        _ = await client.status()
        await lane.setMode(.normal)
        await lane.enqueue([invalid])
        let count = await lane.recorded().count
        #expect(await client.call(method: "hosted") == .failure(.lane(.refused(status: 401, code: "token_invalid"))))
        let requests = await lane.recorded().dropFirst(count)
        #expect(requests.map(\.path) == ["/manager/auth/start", "/manager/auth/finish", "/mcp"])
        #expect(requests.map { $0.headers["Authorization"] } == [nil, nil, "Bearer token-2"])
    }

    @Test(arguments: [
        (ManagerLaneCallTransport.Answer.response(403, #"{"error":"not_in_scope"}"#), ManagerLaneCallError.notInScope),
        (.response(200, #"{"jsonrpc":"2.0","id":1,"error":{"code":-32602,"message":"secret text"}}"#), .rpcError(code: -32602)),
        (.tooLarge, .replyTooLarge),
        (.disconnected, .lane(.unreachable)),
        (.response(202, ""), .lane(.badResponse)),
        (.response(200, "not json"), .lane(.badResponse)),
        (.response(200, #"{"jsonrpc":"2.0","id":1}"#), .lane(.badResponse)),
        (.response(503, #"{"error":"unavailable"}"#), .lane(.unavailable)),
        (.response(429, #"{"error":"throttled"}"#, ["Retry-After": "30"]), .lane(.throttled(retryAfterSeconds: 30))),
        (.response(400, #"{"error":"bad_request"}"#), .lane(.refused(status: 400, code: "bad_request")))
    ]) func mapsRpcErrors(answer: ManagerLaneCallTransport.Answer, expected: ManagerLaneCallError) async {
        let lane = ManagerLaneCallTransport()
        let client = callTestClient(lane)
        #expect(await client.connect(password: "password") == .connected)
        await lane.enqueue([answer])
        let count = await lane.recorded().count
        let result = await client.call(method: "hosted")
        #expect(result == .failure(expected))
        #expect(!String(describing: result).contains("secret text"))
        #expect(!String(describing: result).contains("token-1"))
        #expect(await lane.recorded().dropFirst(count).map(\.path) == ["/mcp"])
    }

    @Test func errorCodesAndRetryAfter() {
        #expect(ManagerLaneCallError.needsPassword.code == "needs_password")
        #expect(ManagerLaneCallError.notInScope.code == "not_in_scope")
        #expect(ManagerLaneCallError.replyTooLarge.code == "reply_too_large")
        #expect(ManagerLaneCallError.rpcError(code: -32602).code == "rpc_error")
        #expect(ManagerLaneCallError.lane(.unreachable).code == "lane_unreachable")
        #expect(ManagerLaneCallError.lane(.throttled(retryAfterSeconds: 30)).retryAfterSeconds == 30)
        #expect(ManagerLaneCallError.lane(.busy(retryAfterSeconds: 7)).retryAfterSeconds == 7)
        #expect(ManagerLaneCallError.rpcError(code: -32602).retryAfterSeconds == nil)
        #expect(ManagerLaneCallError.notInScope.retryAfterSeconds == nil)
    }

    @Test(arguments: [
        ManagerLaneCallTransport.Answer.response(500, #"{"error":"failure"}"#),
        .disconnected, .tooLarge, .response(200, "not json"),
        .response(403, #"{"error":"not_in_scope"}"#)
    ]) func untrustedReplyDropsToken(answer: ManagerLaneCallTransport.Answer) async throws {
        let lane = ManagerLaneCallTransport()
        let client = callTestClient(lane)
        #expect(await client.connect(password: "password") == .connected)
        await lane.enqueue([answer])
        guard case .failure = await client.call(method: "hosted") else {
            Issue.record("Expected a failed call")
            return
        }
        let count = await lane.recorded().count
        try expectHosted(await client.call(method: "hosted"))
        let requests = await lane.recorded().dropFirst(count)
        #expect(requests.map(\.path) == ["/manager/auth/start", "/manager/auth/finish", "/mcp"])
        #expect(requests.map { $0.headers["Authorization"] } == [nil, nil, "Bearer token-2"])
    }

    @Test func jsonRpcErrorKeepsToken() async throws {
        let lane = ManagerLaneCallTransport()
        let client = callTestClient(lane)
        #expect(await client.connect(password: "password") == .connected)
        await lane.enqueue([.response(200, #"{"jsonrpc":"2.0","id":1,"error":{"code":-32602,"message":"bad"}}"#)])
        #expect(await client.call(method: "hosted") == .failure(.rpcError(code: -32602)))
        let count = await lane.recorded().count
        try expectHosted(await client.call(method: "hosted"))
        let requests = await lane.recorded().dropFirst(count)
        #expect(requests.map(\.path) == ["/mcp"])
        #expect(requests.map { $0.headers["Authorization"] } == ["Bearer token-1"])
    }

    @Test func noCredentialDoesNotReadPortOrSend() async {
        let lane = ManagerLaneCallTransport()
        let port = ManagerLaneCallPort()
        let client = callTestClient(lane, port: port)
        #expect(await client.call(method: "hosted") == .failure(.needsPassword))
        #expect(port.reads() == 0)
        #expect(await lane.recorded().isEmpty)
    }

    @Test func missingPortDoesNotSend() async {
        let lane = ManagerLaneCallTransport()
        let port = ManagerLaneCallPort()
        let client = callTestClient(lane, port: port)
        #expect(await client.connect(password: "password") == .connected)
        port.set(nil)
        let count = await lane.recorded().count
        #expect(await client.call(method: "hosted") == .failure(.lane(.laneNotRunning)))
        #expect(await lane.recorded().count == count)
    }

    @Test func userCheckLatchStopsCallAndAutomaticCheck() async {
        let lane = ManagerLaneCallTransport()
        let client = callTestClient(lane)
        #expect(await client.connect(password: "password") == .connected)
        await lane.expirePing()
        await lane.setMode(.finishThrottle)
        let failure = ManagerLaneCheck(.failed(.throttled(retryAfterSeconds: 1)), failedStep: .finish, serverVerified: false)
        #expect(await client.statusCheck() == failure)
        let count = await lane.recorded().count
        #expect(await client.call(method: "hosted") == .failure(.lane(.throttled(retryAfterSeconds: 1))))
        #expect(await client.check() == failure)
        #expect(await lane.recorded().count == count)
    }

    @Test func failedCallExchangeLatchesUntilUserStatus() async throws {
        let lane = ManagerLaneCallTransport()
        let client = callTestClient(lane)
        #expect(await client.connect(password: "password") == .connected)
        await lane.enqueue([invalid])
        await lane.setMode(.finishThrottle)
        let count = await lane.recorded().count
        #expect(await client.call(method: "hosted") == .failure(.lane(.throttled(retryAfterSeconds: 1))))
        #expect(await lane.recorded().dropFirst(count).map(\.path) == ["/mcp", "/manager/auth/start", "/manager/auth/finish"])
        let stopped = await lane.recorded().count
        let failure = ManagerLaneCheck(.failed(.throttled(retryAfterSeconds: 1)), failedStep: .finish, serverVerified: false)
        #expect(await client.check() == failure)
        #expect(await client.call(method: "hosted") == .failure(.lane(.throttled(retryAfterSeconds: 1))))
        #expect(await lane.recorded().count == stopped)
        await lane.setMode(.normal)
        #expect(await client.statusCheck() == ManagerLaneCheck(.connected, serverVerified: true))
        let rearmed = await lane.recorded().count
        try expectHosted(await client.call(method: "hosted"))
        let requests = await lane.recorded().dropFirst(rearmed)
        #expect(requests.map(\.path) == ["/mcp"])
        #expect(requests.map { $0.headers["Authorization"] } == ["Bearer token-2"])
    }

    @Test func unauthorizedExchangeDropsCredential() async {
        let lane = ManagerLaneCallTransport()
        let client = callTestClient(lane)
        #expect(await client.connect(password: "password") == .connected)
        await lane.enqueue([invalid])
        await lane.setMode(.unauthorized)
        let count = await lane.recorded().count
        #expect(await client.call(method: "hosted") == .failure(.lane(.passwordWrong)))
        #expect(await lane.recorded().dropFirst(count).map(\.path) == ["/mcp", "/manager/auth/start", "/manager/auth/finish"])
        let stopped = await lane.recorded().count
        #expect(await client.call(method: "hosted") == .failure(.needsPassword))
        #expect(await lane.recorded().count == stopped)
    }
}
