import Foundation
import Testing
@testable import MootManager

private actor SuspendedCheck {
    let events: AsyncStream<Void>
    private let signal: AsyncStream<Void>.Continuation
    private var pending: CheckedContinuation<ManagerLaneCheck, Never>?
    init() { (events, signal) = AsyncStream.makeStream() }
    func check() async -> ManagerLaneCheck {
        await withCheckedContinuation { continuation in
            pending = continuation
            signal.yield(())
        }
    }
    func release() { pending?.resume(returning: ManagerLaneCheck(.failed(.daemonNotVerified), failedStep: .finish)); pending = nil }
}

private actor RestartProbe {
    let events: AsyncStream<String>
    private let signal: AsyncStream<String>.Continuation
    private var count = 0
    init() { (events, signal) = AsyncStream.makeStream() }
    func check() -> ManagerLaneCheck {
        count += 1
        signal.yield("check")
        return ManagerLaneCheck(.failed(.daemonNotVerified), failedStep: .finish)
    }
    func sleep(_ seconds: Int) {
        signal.yield("sleep:\(seconds)")
    }
    func checks() -> Int { count }
}

@Suite struct ManagerLaneKeepAliveLifecycleTests {
    @Test func userRecordSupersedesInFlightCheck() async {
        let probe = SuspendedCheck()
        let loop = ManagerLaneKeepAlive(check: { await probe.check() }, clock: { Date(timeIntervalSince1970: 0) })
        let task = Task { await loop.tick() }
        var events = await probe.events.makeAsyncIterator()
        _ = await events.next()
        await loop.record(userCheck: ManagerLaneCheck(.connected))
        await probe.release()
        #expect(await task.value == .stop)
        #expect(await loop.latest() == ManagerLaneKeepAliveStatus(outcome: .connected, checkedAt: Date(timeIntervalSince1970: 0), automatic: true))
    }

    @Test func userRecordRearmsAfterPolicyStop() async {
        let probe = RestartProbe()
        let (stamps, stamp) = AsyncStream<Void>.makeStream()
        let loop = ManagerLaneKeepAlive(check: { await probe.check() }, sleep: { await probe.sleep($0) }, clock: {
            stamp.yield(())
            return Date(timeIntervalSince1970: 0)
        })
        var events = await probe.events.makeAsyncIterator()
        var stamped = stamps.makeAsyncIterator()
        await loop.start()
        #expect(await events.next() == "check")
        _ = await stamped.next()
        #expect(await loop.latest().automatic == false)
        await loop.record(userCheck: ManagerLaneCheck(.connected))
        #expect(await events.next() == "sleep:5")
        #expect(await events.next() == "check")
        await loop.stop()
        #expect(await probe.checks() == 2)
    }

    @Test func explicitStopPreventsRecordRearming() async {
        let probe = ParkingProbe()
        let loop = ManagerLaneKeepAlive(check: { await probe.check() }, sleep: { try await probe.sleep($0) })
        var events = await probe.events.makeAsyncIterator()
        await loop.start()
        #expect(await events.next() == "check")
        #expect(await events.next() == "sleep:1:5")
        await loop.stop()
        #expect(await events.next() == "cancel:1")
        await loop.record(userCheck: ManagerLaneCheck(.connected))
        #expect(await loop.latest().outcome == .connected)
        #expect(await loop.loopLaunches == 1)
    }
}
