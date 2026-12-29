import Foundation
import Testing
@testable import MootManager

private actor LoopProbe {
    enum Done: Error { case done }
    var outcomes: [ManagerLaneOutcome]
    var events: [String] = []
    var sleeps = 0
    let stopAfter: Int
    init(_ outcomes: [ManagerLaneOutcome], stopAfter: Int) {
        self.outcomes = outcomes
        self.stopAfter = stopAfter
    }
    func check() -> ManagerLaneCheck {
        events.append("check")
        let outcome = outcomes.removeFirst()
        return ManagerLaneCheck(outcome, serverVerified: outcome == .connected)
    }
    func sleep(_ seconds: Int) throws {
        events.append("sleep:\(seconds)")
        sleeps += 1
        if sleeps == stopAfter { throw Done.done }
    }
    func recorded() -> [String] { events }
}

@Suite struct ManagerLaneKeepAliveTests {
    @Test func cadenceChecksBeforeSleeping() async {
        let probe = LoopProbe([.connected, .connected, .connected], stopAfter: 3)
        let loop = ManagerLaneKeepAlive(check: { await probe.check() }, sleep: { try await probe.sleep($0) }, clock: { Date(timeIntervalSince1970: 0) })
        await loop.run(firstWait: nil)
        #expect(await probe.recorded() == ["check", "sleep:5", "check", "sleep:5", "check", "sleep:5"])
        #expect(await loop.latest() == ManagerLaneKeepAliveStatus(outcome: .connected, checkedAt: Date(timeIntervalSince1970: 0), automatic: true))
    }

    @Test func daemonNotVerifiedStopsWithoutSleeping() async {
        let probe = LoopProbe([.failed(.daemonNotVerified)], stopAfter: 1)
        let loop = ManagerLaneKeepAlive(check: { await probe.check() }, sleep: { try await probe.sleep($0) }, clock: { Date(timeIntervalSince1970: 0) })
        await loop.run(firstWait: nil)
        #expect(await probe.recorded() == ["check"])
        #expect(await loop.latest() == ManagerLaneKeepAliveStatus(outcome: .failed(.daemonNotVerified), checkedAt: Date(timeIntervalSince1970: 0), automatic: false))
    }

    @Test(arguments: [(ManagerLaneOutcome.failed(.throttled(retryAfterSeconds: 30)), 30),
                      (.failed(.busy(retryAfterSeconds: 12)), 12)])
    func retryAfterIsHonored(example: (ManagerLaneOutcome, Int)) async {
        let probe = LoopProbe([example.0], stopAfter: 1)
        let loop = ManagerLaneKeepAlive(check: { await probe.check() }, sleep: { try await probe.sleep($0) })
        await loop.run(firstWait: nil)
        #expect(await probe.recorded() == ["check", "sleep:\(example.1)"])
    }

    @Test func daemonDownContinuesUntilConnected() async {
        let probe = LoopProbe([.failed(.laneNotRunning), .failed(.unreachable), .connected], stopAfter: 3)
        let loop = ManagerLaneKeepAlive(check: { await probe.check() }, sleep: { try await probe.sleep($0) })
        await loop.run(firstWait: nil)
        #expect(await probe.recorded() == ["check", "sleep:5", "check", "sleep:5", "check", "sleep:5"])
        #expect(await loop.latest().automatic)
        #expect(await loop.latest().outcome == .connected)
    }

    @Test func needsPasswordContinues() async {
        let probe = LoopProbe([.needsPassword, .connected], stopAfter: 2)
        let loop = ManagerLaneKeepAlive(check: { await probe.check() }, sleep: { try await probe.sleep($0) })
        await loop.run(firstWait: nil)
        #expect(await probe.recorded() == ["check", "sleep:5", "check", "sleep:5"])
        #expect(await loop.latest().automatic)
    }

    @Test func initialStatusAndRecordBeforeStart() async {
        let probe = LoopProbe([.connected], stopAfter: 1)
        let loop = ManagerLaneKeepAlive(check: { await probe.check() }, sleep: { try await probe.sleep($0) }, clock: { Date(timeIntervalSince1970: 0) })
        #expect(await loop.latest() == ManagerLaneKeepAliveStatus(outcome: nil, checkedAt: nil, automatic: true))
        await loop.record(userCheck: ManagerLaneCheck(.needsPassword))
        #expect(await loop.latest() == ManagerLaneKeepAliveStatus(outcome: .needsPassword, checkedAt: Date(timeIntervalSince1970: 0), automatic: true))
        #expect(await probe.recorded().isEmpty)
    }
}
