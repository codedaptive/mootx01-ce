import Foundation
import Testing
@testable import MootManager

@Suite struct ManagerLaneKeepAliveIntegrationTests {
    @Test func noCredentialNeverSends() async {
        let transport = ManagerLaneKeepAliveTransport()
        let client = keepAliveTestClient(transport)
        let loop = ManagerLaneKeepAlive(check: { await client.check() })
        for _ in 0..<3 {
            #expect(await loop.tick() == .wait(seconds: 5))
            #expect(await loop.latest().outcome == .needsPassword)
        }
        #expect(await transport.count() == 0)
    }

    @Test func wrongPasswordDropsCredentialBeforeNextTick() async {
        let transport = ManagerLaneKeepAliveTransport()
        let client = keepAliveTestClient(transport)
        let loop = ManagerLaneKeepAlive(check: { await client.check() })
        #expect(await client.connect(password: "password") == .connected)
        #expect(await transport.count() == 3)
        await transport.expire()
        await transport.setMode(.unauthorized)
        #expect(await loop.tick() == .stop)
        #expect(await loop.latest().outcome == .failed(.passwordWrong))
        #expect(await transport.count() == 6)
        #expect(await loop.tick() == .wait(seconds: 5))
        #expect(await loop.latest().outcome == .needsPassword)
        #expect(await transport.count() == 6)
    }

    @Test func userStatusAfterUnverifiedRearms() async {
        let transport = ManagerLaneKeepAliveTransport()
        let client = keepAliveTestClient(transport)
        let loop = ManagerLaneKeepAlive(check: { await client.check() })
        #expect(await client.connect(password: "password") == .connected)
        await transport.expire()
        await transport.setMode(.badSignature)
        #expect(await loop.tick() == .stop)
        #expect(await loop.latest().automatic == false)
        await transport.setMode(.success)
        _ = await HTTPReadAPI.applyLaneControl(path: "/api/control/lane/status", body: Data(), client: client, keepAlive: loop)
        #expect(await loop.latest().outcome == .connected)
        #expect(await loop.latest().automatic == true)
    }

    @Test func malformedControlDoesNotRecord() async {
        let transport = ManagerLaneKeepAliveTransport()
        let client = keepAliveTestClient(transport)
        let loop = ManagerLaneKeepAlive(check: { await client.check() })
        await loop.record(userCheck: ManagerLaneCheck(.failed(.daemonNotVerified)))
        let before = await loop.latest()
        let response = await HTTPReadAPI.applyLaneControl(path: "/api/control/lane/connect", body: Data("{}".utf8), client: client, keepAlive: loop)
        #expect(!response.ok)
        #expect(await loop.latest() == before)
        #expect(await transport.count() == 0)
    }

    @Test func laneRouteServesCachedStatusAndRejectsForeignOrigin() async throws {
        let transport = ManagerLaneKeepAliveTransport()
        let client = keepAliveTestClient(transport)
        let manager = MootManager(config: ManagerConfig(storeURL: URL(fileURLWithPath: "/tmp/lane-route-unused.sqlite")))
        let api = HTTPReadAPI(manager: manager, port: 0, controlToken: "test-control-token", startInstant: Date(timeIntervalSince1970: 0), laneClient: client)
        try await api.start()
        defer { Task { await api.stop() } }
        let port = await api.boundPort()
        let response = try await loopbackHTTP(port: port, path: "/api/lane")
        #expect(response.status == 200)
        let body = try #require(JSONSerialization.jsonObject(with: Data(response.body.utf8)) as? [String: Any])
        #expect(body["state"] as? String == "not_checked")
        #expect(await transport.count() == 0)
        let rejected = try await loopbackHTTP(port: port, path: "/api/lane", headers: ["Origin": "http://evil.example"])
        #expect(rejected.status == 403)
        #expect(await transport.count() == 0)
    }

    @Test func readResponseDoesNotCallLane() async throws {
        let transport = ManagerLaneKeepAliveTransport()
        let client = keepAliveTestClient(transport)
        let manager = MootManager(config: ManagerConfig(storeURL: URL(fileURLWithPath: "/tmp/lane-read-unused.sqlite")))
        let api = HTTPReadAPI(manager: manager, port: 0, controlToken: "test-control-token", startInstant: Date(timeIntervalSince1970: 0), laneClient: client)
        for _ in 0..<2 {
            let response = await api.laneConnectionResponse()
            #expect(response.status == 200)
            let body = try #require(JSONSerialization.jsonObject(with: response.body) as? [String: Any])
            #expect(body["state"] as? String == "not_checked")
        }
        #expect(await transport.count() == 0)
    }
}
