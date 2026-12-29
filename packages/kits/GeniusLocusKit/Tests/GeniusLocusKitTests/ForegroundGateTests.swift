import Foundation
import Synchronization
import Testing
@testable import GeniusLocusKit

@Suite("Foreground gate")
struct ForegroundGateTests {
    @Test("busy while enters exceed leaves", arguments: [
        (enters: 0, leaves: 0, busy: false),
        (enters: 1, leaves: 0, busy: true),
        (enters: 2, leaves: 1, busy: true),
        (enters: 2, leaves: 2, busy: false),
    ])
    func busyWhileEntersExceedLeaves(_ row: (enters: Int, leaves: Int, busy: Bool)) {
        let gate = ForegroundGate()
        for _ in 0..<row.enters { gate.enter() }
        for _ in 0..<row.leaves { gate.leave() }
        #expect(gate.isBusy == row.busy)
    }

    @Test(arguments: [
        (enters: 0, leaves: 0, allowed: true),
        (enters: 1, leaves: 0, allowed: false),
        (enters: 1, leaves: 1, allowed: true),
        (enters: 2, leaves: 1, allowed: false),
    ])
    func mayClaim(_ row: (enters: Int, leaves: Int, allowed: Bool)) async {
        let gate = ForegroundGate()
        for _ in 0..<row.enters { gate.enter() }
        for _ in 0..<row.leaves { gate.leave() }
        #expect(await gate.mayClaim() == row.allowed)
    }

    @Test(arguments: [(enters: 0, mayContinue: true), (enters: 1, mayContinue: false)])
    func rootRebuildMayContinue(_ row: (enters: Int, mayContinue: Bool)) {
        final class Counter: Sendable {
            let value = Mutex(0)
        }
        let gate = ForegroundGate()
        for _ in 0..<row.enters { gate.enter() }
        let calls = Counter()
        ForegroundGate.$rootRebuildStepProbe.withValue({ calls.value.withLock { $0 += 1 } }) {
            #expect(gate.rootRebuildMayContinue == row.mayContinue)
            #expect(gate.rootRebuildMayContinue == row.mayContinue)
        }
        #expect(calls.value.withLock { $0 } == 2)
    }

    @Test("lastLeftAt is the latest clocked leave; a clockless leave sets none", arguments: [
        (leaves: [] as [Double?], lastLeftAt: nil as Double?, busy: false),
        (leaves: [nil], lastLeftAt: nil, busy: false),
        (leaves: [100], lastLeftAt: 100, busy: false),
        (leaves: [100, 40], lastLeftAt: 100, busy: false),
        (leaves: [40, nil, 100], lastLeftAt: 100, busy: false),
    ])
    func lastLeftAtIsTheLatestClockedLeave(_ row: (leaves: [Double?], lastLeftAt: Double?, busy: Bool)) {
        let gate = ForegroundGate()
        for _ in row.leaves { gate.enter() }
        for leave in row.leaves {
            if let leave { gate.leave(now: Date(timeIntervalSince1970: leave)) } else { gate.leave() }
        }
        #expect(gate.lastLeftAt == row.lastLeftAt.map { Date(timeIntervalSince1970: $0) })
        #expect(gate.isBusy == row.busy)
    }
}
