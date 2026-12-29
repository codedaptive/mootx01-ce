import Foundation
import Testing
@testable import MootManager

@Suite struct ManagerLaneKeepAliveUserCheckTests {
    @Test func unverifiedFinishRefusalStopsAutomaticChecks() async {
        let probe = ParkingProbe()
        let loop = ManagerLaneKeepAlive(check: { await probe.check() }, sleep: { try await probe.sleep($0) }, clock: { Date(timeIntervalSince1970: 0) })
        var events = await probe.events.makeAsyncIterator()
        await loop.start()
        #expect(await events.next() == "check")
        #expect(await events.next() == "sleep:1:5")

        await loop.record(userCheck: ManagerLaneCheck(.failed(.throttled(retryAfterSeconds: 1)), failedStep: .finish, serverVerified: false))
        #expect(await loop.latest().automatic == false)
        #expect(await loop.latest().outcome == .failed(.throttled(retryAfterSeconds: 1)))
        #expect(await loop.loopLaunches == 1)
        #expect(await events.next() == "cancel:1")
        await loop.stop()
    }

    @Test func startRefusalRearmsAutomaticChecks() async {
        let probe = ParkingProbe()
        let loop = ManagerLaneKeepAlive(check: { await probe.check() }, sleep: { try await probe.sleep($0) }, clock: { Date(timeIntervalSince1970: 0) })
        var events = await probe.events.makeAsyncIterator()
        await loop.start()
        #expect(await events.next() == "check")
        #expect(await events.next() == "sleep:1:5")

        await loop.record(userCheck: ManagerLaneCheck(.failed(.throttled(retryAfterSeconds: 1)), failedStep: .start))
        #expect(await loop.latest().automatic == true)
        #expect(await loop.latest().outcome == .failed(.throttled(retryAfterSeconds: 1)))
        #expect(await loop.loopLaunches == 2)
        let first = await events.next()
        let second = await events.next()
        #expect(Set([first, second]) == Set(["cancel:1", "sleep:2:5"]))
        await loop.stop()
        #expect(await events.next() == "cancel:2")
    }
}
