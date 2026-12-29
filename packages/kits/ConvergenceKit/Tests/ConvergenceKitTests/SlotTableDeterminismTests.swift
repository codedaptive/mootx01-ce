import Testing
import Foundation
import ConvergenceKit

// MARK: - Determinism test

@Suite("SlotTable: determinism with injected clock")
struct SlotTableDeterminismTests {

    @Test("same inputs produce identical decisions")
    func sameInputsSameOutput() {
        // Fixed reference time: the ghost slot was claimed 2 hours earlier, past the 1-hour ghost window
        let epoch = Date(timeIntervalSince1970: 1_750_000_000)
        let twoHoursEarlier = epoch.addingTimeInterval(-(2 * 60 * 60))
        let ghost = ghostSlot(number: 4, claimedAt: twoHoursEarlier)
        // Fill remaining 14 slots with recent activity
        let recentDate = epoch.addingTimeInterval(-60)
        var slots = (1...15).filter { $0 != 4 }
            .map { activeSlot(number: $0, lastActiveDate: recentDate) }
        slots.append(ghost)

        let table = SlotTable(slots: slots)
        // Call three times with the same fixed clock
        let d1 = table.claimSlot(for: UUID(), preferring: nil, now: fixedClock(epoch))
        let d2 = table.claimSlot(for: UUID(), preferring: nil, now: fixedClock(epoch))
        let d3 = table.claimSlot(for: UUID(), preferring: nil, now: fixedClock(epoch))

        switch (d1, d2, d3) {
        case (.evictionCandidate(let a), .evictionCandidate(let b), .evictionCandidate(let c)):
            #expect(a.slot == 4, "first call should choose ghost slot 4")
            #expect(b.slot == 4, "second call should choose same slot")
            #expect(c.slot == 4, "third call should choose same slot")
        default:
            Issue.record("expected evictionCandidate(4) on all three calls, got \(d1), \(d2), \(d3)")
        }
    }
}
