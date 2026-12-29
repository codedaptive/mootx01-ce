import Foundation
import Testing
@testable import MootManager
@testable import MootManagerTestSupport

@Suite struct ManagerLaneClientTokenPortRaceTests {
    @Test func connectFinishingOnAAfterBWasSeenDoesNotHoldItsToken() async {
        let lane = ManagerLaneClientTokenTransport()
        let port = LanePortBox()
        let client = ManagerLaneClient(portReader: { port.read() }, transport: lane,
            deriveSaltedPassword: { _, _, _ in Data(repeating: 42, count: 32) },
            randomBytes: { Array(repeating: 7, count: $0) })
        #expect(await client.connect(password: "password") == .connected)
        await lane.suspendNextPing(invalid: false)
        var events = await lane.suspended.makeAsyncIterator()
        let connecting = Task { await client.connect(password: "password") }
        _ = await events.next()
        await lane.release()
        #expect(await connecting.value == .connected)
        await lane.blockPort(23456)
        port.set(23456)
        #expect(await client.status() == .failed(.unreachable))
        port.set(12345)
        #expect(await client.status() == .connected)
        let afterMove = Array(await lane.recorded().dropFirst(6))
        #expect(afterMove.map(\.port) == [23456, 12345, 12345, 12345])
        #expect(afterMove.map(\.path) == ["/manager/auth/start", "/manager/auth/start", "/manager/auth/finish", "/mcp"])
        #expect(afterMove.dropFirst().first?.path == "/manager/auth/start")
        #expect(afterMove.allSatisfy { $0.headers["Authorization"] != "Bearer token-1" && $0.headers["Authorization"] != "Bearer token-2" })
    }

    @Test func statusFinishOnAAfterBWasSeenDoesNotUseItsToken() async {
        let lane = ManagerLaneClientTokenTransport()
        let port = LanePortBox()
        let client = ManagerLaneClient(portReader: { port.read() }, transport: lane,
            deriveSaltedPassword: { _, _, _ in Data(repeating: 42, count: 32) },
            randomBytes: { Array(repeating: 7, count: $0) })
        #expect(await client.connect(password: "password") == .connected)
        await lane.expire()
        await lane.suspendNextFinish()
        var events = await lane.suspended.makeAsyncIterator()
        let checking = Task { await client.status() }
        _ = await events.next()
        await lane.release()
        #expect(await checking.value == .connected)
        port.set(23456)
        #expect(await client.status() == .connected)
        let beforeReturn = await lane.recorded().count
        port.set(12345)
        #expect(await client.status() == .connected)
        let all = await lane.recorded()
        let backOnA = Array(all.dropFirst(beforeReturn))
        #expect(backOnA.first?.port == 12345)
        #expect(backOnA.first?.path == "/manager/auth/start")
        #expect(backOnA.map(\.path) == ["/manager/auth/start", "/manager/auth/finish", "/mcp"])
        let onB = all.filter { $0.port == 23456 }
        #expect(onB.map(\.path) == ["/manager/auth/start", "/manager/auth/finish", "/mcp"])
        #expect(onB.allSatisfy { $0.headers["Authorization"] != "Bearer token-1" && $0.headers["Authorization"] != "Bearer token-2" })
    }

    @Test func staleStatusOnAEpochDoesNotDropSameKeysStoredOnB() async {
        let lane = ManagerLaneClientTokenTransport()
        let port = LanePortBox()
        let client = ManagerLaneClient(portReader: { port.read() }, transport: lane,
            deriveSaltedPassword: { _, _, _ in Data(repeating: 42, count: 32) },
            randomBytes: { Array(repeating: 7, count: $0) })
        #expect(await client.connect(password: "same-password") == .connected)
        await lane.expire()
        await lane.suspendStaleStart()
        var events = await lane.suspended.makeAsyncIterator()
        let checking = Task { await client.status() }
        _ = await events.next()
        await lane.release()
        #expect(await checking.value == .failed(.credentialStale))
        port.set(23456)
        #expect(await client.connect(password: "same-password") == .connected)
        #expect(await client.status() == .connected)
        let afterMove = Array(await lane.recorded().dropFirst(5))
        #expect(afterMove.map(\.port) == [23456, 23456, 23456, 23456])
        #expect(afterMove.map(\.path) == ["/manager/auth/start", "/manager/auth/finish", "/mcp", "/mcp"])
        #expect(afterMove.last?.headers["Authorization"] == "Bearer token-2")
        #expect(afterMove.allSatisfy { $0.headers["Authorization"] != "Bearer token-1" })
    }
}
