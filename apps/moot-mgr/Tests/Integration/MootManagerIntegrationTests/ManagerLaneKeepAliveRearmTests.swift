import Foundation
import Testing
@testable import MootManager

actor ParkingProbe {
    let events: AsyncStream<String>
    private let signal: AsyncStream<String>.Continuation
    private var pending: [Int: CheckedContinuation<Void, any Error>] = [:]
    private var sleepCount = 0
    private var checkCount = 0

    init() { (events, signal) = AsyncStream.makeStream() }

    func check() -> ManagerLaneCheck {
        checkCount += 1
        signal.yield("check")
        return ManagerLaneCheck(.connected, serverVerified: true)
    }

    func sleep(_ seconds: Int) async throws {
        sleepCount += 1
        let id = sleepCount
        try await withTaskCancellationHandler {
            try await withCheckedThrowingContinuation { continuation in
                pending[id] = continuation
                signal.yield("sleep:\(id):\(seconds)")
            }
        } onCancel: {
            Task { await self.cancel(id) }
        }
    }

    private func cancel(_ id: Int) {
        guard let continuation = pending.removeValue(forKey: id) else { return }
        continuation.resume(throwing: CancellationError())
        signal.yield("cancel:\(id)")
    }

    func release(_ id: Int) { pending.removeValue(forKey: id)?.resume() }
    func counts() -> (Int, Int) { (checkCount, sleepCount) }
}

@Suite struct ManagerLaneKeepAliveRearmTests {
    @Test func recordCancelsSleepingLoopAndRearmsOnce() async {
        let probe = ParkingProbe()
        let loop = ManagerLaneKeepAlive(check: { await probe.check() }, sleep: { try await probe.sleep($0) })
        var events = await probe.events.makeAsyncIterator()
        await loop.start()
        #expect(await events.next() == "check")
        #expect(await events.next() == "sleep:1:5")

        await loop.record(userCheck: ManagerLaneCheck(.connected))
        #expect(await loop.loopLaunches == 2)
        let first = await events.next()
        let second = await events.next()
        #expect(Set([first, second]) == Set(["cancel:1", "sleep:2:5"]))
        await probe.release(2)
        #expect(await events.next() == "check")
        #expect(await events.next() == "sleep:3:5")
        let counts = await probe.counts()
        #expect(counts.0 == 2)
        #expect(counts.1 == 3)
        await loop.stop()
        #expect(await events.next() == "cancel:3")
    }
}
