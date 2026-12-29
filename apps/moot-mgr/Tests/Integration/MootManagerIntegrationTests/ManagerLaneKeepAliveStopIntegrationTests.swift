import Foundation
import Testing
@testable import MootManager

private actor IntegrationSleeps {
    private var waits: [Int] = []
    let stopAt: Int
    init(stopAt: Int) { self.stopAt = stopAt }
    func sleep(_ seconds: Int) throws {
        waits.append(seconds)
        if waits.count == stopAt { throw CancellationError() }
    }
    func recorded() -> [Int] { waits }
}

@Suite struct ManagerLaneKeepAliveStopIntegrationTests {
    @Test func malformedHeldPingReexchangesThenStopsAtUnverifiedFinish() async {
        let transport = ManagerLaneKeepAliveTransport()
        let client = keepAliveTestClient(transport)
        #expect(await client.connect(password: "password") == .connected)
        await transport.setMode(.malformedPing)
        let sleeps = IntegrationSleeps(stopAt: 1)
        let loop = ManagerLaneKeepAlive(check: { await client.check() }, sleep: { try await sleeps.sleep($0) })
        #expect(await loop.tick() == .wait(seconds: 5))
        #expect(await loop.latest().outcome == .failed(.badResponse))
        #expect(await loop.latest().automatic == true)
        await transport.setMode(.finishThrottle)
        #expect(await loop.tick() == .stop)
        #expect(await loop.latest().outcome == .failed(.throttled(retryAfterSeconds: 1)))
        #expect(await loop.latest().automatic == false)
        let requests = Array(await transport.recorded().dropFirst(3))
        #expect(requests.map(\.path) == ["/mcp", "/manager/auth/start", "/manager/auth/finish"])
        #expect(requests.filter { $0.headers["Authorization"] == "Bearer session-1" }.count == 1)
        #expect(requests.first?.headers["Authorization"] == "Bearer session-1")
    }

    @Test(arguments: [ManagerLaneKeepAliveTransport.Mode.finishThrottle, .malformedFinish])
    func unverifiedFinishStopsAfterOneProof(mode: ManagerLaneKeepAliveTransport.Mode) async {
        let transport = ManagerLaneKeepAliveTransport()
        let client = keepAliveTestClient(transport)
        #expect(await client.connect(password: "password") == .connected)
        await transport.expire()
        await transport.setMode(mode)
        let sleeps = IntegrationSleeps(stopAt: 1)
        let loop = ManagerLaneKeepAlive(check: { await client.check() }, sleep: { try await sleeps.sleep($0) })
        await loop.run(firstWait: nil)
        #expect(await transport.recorded().dropFirst(3).map(\.path) == ["/mcp", "/manager/auth/start", "/manager/auth/finish"])
        #expect(await sleeps.recorded().isEmpty)
        #expect(await loop.latest().automatic == false)
    }

    @Test(arguments: [(ManagerLaneKeepAliveTransport.Mode.startThrottle, 30), (.startBusy, 5)])
    func startRefusalsWaitAndTryAgain(example: (ManagerLaneKeepAliveTransport.Mode, Int)) async {
        let transport = ManagerLaneKeepAliveTransport()
        let client = keepAliveTestClient(transport)
        #expect(await client.connect(password: "password") == .connected)
        await transport.expire()
        await transport.setMode(example.0)
        let sleeps = IntegrationSleeps(stopAt: 2)
        let loop = ManagerLaneKeepAlive(check: { await client.check() }, sleep: { try await sleeps.sleep($0) })
        await loop.run(firstWait: nil)
        #expect(await transport.recorded().dropFirst(3).map(\.path) == ["/mcp", "/manager/auth/start", "/manager/auth/start"])
        #expect(await sleeps.recorded() == [example.1, example.1])
        #expect(await loop.latest().automatic)
    }

    @Test func userStatusRearmsAfterFinishStop() async {
        let transport = ManagerLaneKeepAliveTransport()
        let client = keepAliveTestClient(transport)
        #expect(await client.connect(password: "password") == .connected)
        await transport.expire()
        await transport.setMode(.finishThrottle)
        let (stamps, stamp) = AsyncStream<Void>.makeStream()
        let sleeps = IntegrationSleeps(stopAt: 1)
        let loop = ManagerLaneKeepAlive(check: { await client.check() }, sleep: { try await sleeps.sleep($0) }, clock: {
            stamp.yield(())
            return Date(timeIntervalSince1970: 0)
        })
        var events = stamps.makeAsyncIterator()
        await loop.start()
        _ = await events.next()
        #expect(await loop.latest().automatic == false)
        await transport.setMode(.success)
        _ = await HTTPReadAPI.applyLaneControl(path: "/api/control/lane/status", body: Data(), client: client, keepAlive: loop)
        #expect(await loop.latest().outcome == .connected)
        #expect(await loop.latest().automatic == true)
        #expect(await loop.loopLaunches == 2)
        await loop.stop()
    }

    @Test func laneGetNeverDisclosesVerifiedToken() async throws {
        let transport = ManagerLaneKeepAliveTransport()
        let client = keepAliveTestClient(transport)
        #expect(await client.connect(password: "password") == .connected)
        let manager = MootManager(config: ManagerConfig(storeURL: URL(fileURLWithPath: "/tmp/lane-token-read-unused.sqlite")))
        let api = HTTPReadAPI(manager: manager, port: 0, controlToken: "test-control-token", startInstant: Date(timeIntervalSince1970: 0), laneClient: client)
        let keepAlive = await api.laneKeepAlive
        #expect(await keepAlive.tick() == .wait(seconds: 5))
        try await api.start()
        defer { Task { await api.stop() } }
        let response = try await loopbackHTTP(port: await api.boundPort(), path: "/api/lane")
        #expect(response.status == 200)
        let body = try #require(JSONSerialization.jsonObject(with: Data(response.body.utf8)) as? [String: Any])
        #expect(body["state"] as? String == "connected")
        #expect(!response.body.contains("session-1"))
        #expect(await transport.recorded().last?.headers["Authorization"] == "Bearer session-1")
    }
}
