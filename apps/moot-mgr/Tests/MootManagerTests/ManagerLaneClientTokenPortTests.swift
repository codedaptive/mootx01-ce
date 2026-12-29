import Foundation
import Testing
@testable import MootManager
@testable import MootManagerTestSupport

@Suite struct ManagerLaneClientTokenPortTests {
    @Test func missingPortClearsOldTokenBeforeReturningToA() async {
        let lane = ManagerLaneClientTokenTransport()
        let port = LanePortBox()
        let client = ManagerLaneClient(portReader: { port.read() }, transport: lane,
            deriveSaltedPassword: { _, _, _ in Data(repeating: 42, count: 32) },
            randomBytes: { Array(repeating: 7, count: $0) })
        #expect(await client.connect(password: "password") == .connected)
        port.set(nil)
        #expect(await client.status() == .failed(.laneNotRunning))
        #expect(await lane.recorded().count == 3)
        port.set(12345)
        #expect(await client.status() == .connected)
        let requests = Array(await lane.recorded().dropFirst(3))
        #expect(requests.first?.port == 12345)
        #expect(requests.first?.path == "/manager/auth/start")
        #expect(requests.map(\.path) == ["/manager/auth/start", "/manager/auth/finish", "/mcp"])
        #expect(requests.allSatisfy { $0.headers["Authorization"] != "Bearer token-1" })
    }

    @Test func failedConnectOnBInvalidatesTokenOnA() async {
        let lane = ManagerLaneClientTokenTransport()
        let port = LanePortBox()
        let client = ManagerLaneClient(portReader: { port.read() }, transport: lane,
            deriveSaltedPassword: { _, _, _ in Data(repeating: 42, count: 32) },
            randomBytes: { Array(repeating: 7, count: $0) })
        #expect(await client.connect(password: "password") == .connected)
        await lane.blockPort(23456)
        port.set(23456)
        #expect(await client.connect(password: "password") == .failed(.unreachable))
        port.set(12345)
        #expect(await client.status() == .connected)
        let requests = Array(await lane.recorded().dropFirst(3))
        #expect(requests.map(\.port) == [23456, 12345, 12345, 12345])
        #expect(requests.map(\.path) == ["/manager/auth/start", "/manager/auth/start", "/manager/auth/finish", "/mcp"])
        #expect(requests.dropFirst().first?.path == "/manager/auth/start")
        #expect(requests.allSatisfy { $0.headers["Authorization"] != "Bearer token-1" })
    }

    @Test func portChangeVerifiesBeforeUsingNewToken() async {
        let lane = ManagerLaneClientTokenTransport()
        let port = LanePortBox()
        let client = ManagerLaneClient(portReader: { port.read() }, transport: lane,
            deriveSaltedPassword: { _, _, _ in Data(repeating: 42, count: 32) },
            randomBytes: { Array(repeating: 7, count: $0) })
        #expect(await client.connect(password: "password") == .connected)
        port.set(23456)
        #expect(await client.status() == .connected)
        #expect(await client.status() == .connected)
        let requests = Array(await lane.recorded().dropFirst(3))
        #expect(requests.map(\.port) == [23456, 23456, 23456, 23456])
        #expect(requests.map(\.path) == ["/manager/auth/start", "/manager/auth/finish", "/mcp", "/mcp"])
        #expect(requests.first?.path == "/manager/auth/start")
        #expect(requests.allSatisfy { $0.headers["Authorization"] != "Bearer token-1" })
        #expect(requests.prefix(2).allSatisfy { $0.headers["Authorization"] == nil })
        #expect(requests.suffix(2).map { $0.headers["Authorization"] } == ["Bearer token-2", "Bearer token-2"])
    }

    @Test func returnToOldPortAfterFailedExchangeDoesNotReuseOldToken() async {
        let lane = ManagerLaneClientTokenTransport()
        let port = LanePortBox()
        let client = ManagerLaneClient(portReader: { port.read() }, transport: lane,
            deriveSaltedPassword: { _, _, _ in Data(repeating: 42, count: 32) },
            randomBytes: { Array(repeating: 7, count: $0) })
        #expect(await client.connect(password: "password") == .connected)
        port.set(23456)
        await lane.setMode(.finishThrottle)
        #expect(await client.status() == .failed(.throttled(retryAfterSeconds: 1)))
        let onB = Array(await lane.recorded().dropFirst(3))
        #expect(onB.map(\.port) == [23456, 23456])
        #expect(onB.map(\.path) == ["/manager/auth/start", "/manager/auth/finish"])
        port.set(12345)
        await lane.setMode(.normal)
        #expect(await client.status() == .connected)
        let afterSwitch = Array(await lane.recorded().dropFirst(3))
        let backOnA = Array(afterSwitch.dropFirst(2))
        #expect(backOnA.first?.port == 12345)
        #expect(backOnA.first?.path == "/manager/auth/start")
        #expect(backOnA.map(\.path) == ["/manager/auth/start", "/manager/auth/finish", "/mcp"])
        #expect(afterSwitch.allSatisfy { $0.headers["Authorization"] != "Bearer token-1" })
        #expect(backOnA.last?.headers["Authorization"] == "Bearer token-2")
    }

    @Test func setupClearsOldTokenEvenWhenStartIsThrottled() async {
        let lane = ManagerLaneClientTokenTransport()
        let client = tokenTestClient(lane)
        #expect(await client.connect(password: "password") == .connected)
        await lane.setMode(.startThrottle)
        #expect(await client.setUp(code: "code", password: "secret-password") == .failed(.throttled(retryAfterSeconds: 30)))
        await lane.setMode(.normal)
        #expect(await client.status() == .connected)
        let requests = Array(await lane.recorded().dropFirst(3))
        #expect(requests.map(\.path) == ["/manager/setup", "/manager/auth/start", "/manager/auth/start", "/manager/auth/finish", "/mcp"])
        #expect(requests.allSatisfy { $0.headers["Authorization"] != "Bearer token-1" })
        #expect(requests.last?.headers["Authorization"] == "Bearer token-2")
    }
}
