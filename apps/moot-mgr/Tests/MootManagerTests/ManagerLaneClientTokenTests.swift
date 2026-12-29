import Foundation
import Testing
@testable import MootManager
@testable import MootManagerTestSupport

@Suite struct ManagerLaneClientTokenTests {
    @Test func verifiedTokenIsReusedForThreeStatuses() async {
        let lane = ManagerLaneClientTokenTransport()
        let client = tokenTestClient(lane)
        #expect(await client.connect(password: "password") == .connected)
        for _ in 0..<3 { #expect(await client.status() == .connected) }
        let requests = await lane.recorded()
        #expect(requests.map(\.path) == ["/manager/auth/start", "/manager/auth/finish", "/mcp", "/mcp", "/mcp", "/mcp"])
        #expect(requests.filter { $0.path == "/mcp" }.map { $0.headers["Authorization"] } == ["Bearer token-1", "Bearer token-1", "Bearer token-1", "Bearer token-1"])
    }

    @Test func invalidHeldTokenReexchangesOnceAndReusesNewToken() async {
        let lane = ManagerLaneClientTokenTransport()
        let client = tokenTestClient(lane)
        #expect(await client.connect(password: "password") == .connected)
        await lane.expire()
        #expect(await client.status() == .connected)
        #expect(await client.status() == .connected)
        let requests = Array(await lane.recorded().dropFirst(3))
        #expect(requests.map(\.path) == ["/mcp", "/manager/auth/start", "/manager/auth/finish", "/mcp", "/mcp"])
        #expect(requests.filter { $0.path == "/mcp" }.map { $0.headers["Authorization"] } == ["Bearer token-1", "Bearer token-2", "Bearer token-2"])
    }

    @Test(arguments: [ManagerLaneClientTokenTransport.Mode.badSignature, .finishThrottle])
    func failedFinishNeverHoldsToken(mode: ManagerLaneClientTokenTransport.Mode) async {
        let lane = ManagerLaneClientTokenTransport()
        let client = tokenTestClient(lane)
        #expect(await client.connect(password: "password") == .connected)
        await lane.expire()
        await lane.setMode(mode)
        let failed = await client.status()
        if mode == .badSignature { #expect(failed == .failed(.daemonNotVerified)) }
        if mode == .finishThrottle { #expect(failed == .failed(.throttled(retryAfterSeconds: 1))) }
        await lane.setMode(.normal)
        #expect(await client.status() == .connected)
        let requests = Array(await lane.recorded().dropFirst(3))
        #expect(requests.map(\.path) == ["/mcp", "/manager/auth/start", "/manager/auth/finish", "/manager/auth/start", "/manager/auth/finish", "/mcp"])
        #expect(requests.filter { $0.path == "/mcp" }.map { $0.headers["Authorization"] } == ["Bearer token-1", mode == .badSignature ? "Bearer token-3" : "Bearer token-2"])
    }

    @Test func setupReplacesHeldToken() async {
        let lane = ManagerLaneClientTokenTransport()
        let client = tokenTestClient(lane)
        #expect(await client.connect(password: "password") == .connected)
        #expect(await client.setUp(code: "code", password: "secret-password") == .connected)
        #expect(await client.status() == .connected)
        let requests = Array(await lane.recorded().dropFirst(3))
        #expect(requests.map(\.path) == ["/manager/setup", "/manager/auth/start", "/manager/auth/finish", "/mcp", "/mcp"])
        #expect(requests.filter { $0.path == "/mcp" }.map { $0.headers["Authorization"] } == ["Bearer token-2", "Bearer token-2"])
    }

    @Test func rejectedReexchangeDropsCredentialAndNextStatusSendsNothing() async {
        let lane = ManagerLaneClientTokenTransport()
        let client = tokenTestClient(lane)
        #expect(await client.connect(password: "password") == .connected)
        await lane.expire()
        await lane.setMode(.unauthorized)
        #expect(await client.status() == .failed(.passwordWrong))
        #expect(await client.status() == .needsPassword)
        #expect(await lane.recorded().map(\.path) == ["/manager/auth/start", "/manager/auth/finish", "/mcp", "/mcp", "/manager/auth/start", "/manager/auth/finish"])
    }

    @Test func freshTokenInvalidDoesNotRetry() async {
        let lane = ManagerLaneClientTokenTransport()
        let client = tokenTestClient(lane)
        #expect(await client.connect(password: "password") == .connected)
        await lane.setMode(.invalidFreshPing)
        #expect(await client.status() == .failed(.refused(status: 401, code: "token_invalid")))
        #expect(Array(await lane.recorded().dropFirst(3)).map(\.path) == ["/mcp", "/manager/auth/start", "/manager/auth/finish", "/mcp"])
        await lane.setMode(.normal)
        #expect(await client.status() == .connected)
        #expect(Array(await lane.recorded().dropFirst(7)).map(\.path) == ["/manager/auth/start", "/manager/auth/finish", "/mcp"])
    }
}
