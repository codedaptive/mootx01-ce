import Testing
import Foundation
import ConvergenceKit

// MARK: - Exhaustion tests

@Suite("SlotTable: exhaustion verdict")
struct SlotTableExhaustionTests {

    @Test("all 15 slots recently active: exhausted")
    func allRecentlyActive() {
        let now = Date()
        // All 15 slots active 60 seconds ago — well inside both windows
        let full = (1...15).map { activeSlot(number: $0, lastActiveDate: now.addingTimeInterval(-60)) }
        let table = SlotTable(slots: full)
        let decision = table.claimSlot(for: UUID(), preferring: nil, now: fixedClock(now))
        guard case .exhausted = decision else {
            Issue.record("expected exhausted, got \(decision)")
            return
        }
    }
}
