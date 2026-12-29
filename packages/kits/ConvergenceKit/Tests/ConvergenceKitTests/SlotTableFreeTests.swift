import Testing
import Foundation
import ConvergenceKit

@Suite("SlotTable: claim on free registry")
struct SlotTableFreeTests {

    @Test("empty registry returns freeSlot(1)")
    func emptyRegistry() {
        let table = SlotTable(slots: [])
        let decision = table.claimSlot(for: UUID(), preferring: nil,
                                       now: fixedClock(Date()))
        guard case .freeSlot(1) = decision else {
            Issue.record("expected freeSlot(1), got \(decision)")
            return
        }
    }

    @Test("preferred free slot is honoured")
    func preferredFreeSlot() {
        let now = Date()
        // slots 1–4 occupied (recently active), prefer 7 which is free
        let occupied = (1...4).map { activeSlot(number: $0, lastActiveDate: now.addingTimeInterval(-60)) }
        let table = SlotTable(slots: occupied)
        let decision = table.claimSlot(for: UUID(), preferring: 7, now: fixedClock(now))
        guard case .freeSlot(7) = decision else {
            Issue.record("expected freeSlot(7), got \(decision)")
            return
        }
    }

    @Test("preferred slot occupied: lowest free slot chosen")
    func preferredOccupied() {
        let now = Date()
        // slots 1, 2, 4 occupied; prefer 1 (occupied) → expect 3
        let occupied = [1, 2, 4].map { activeSlot(number: $0, lastActiveDate: now.addingTimeInterval(-30)) }
        let table = SlotTable(slots: occupied)
        let decision = table.claimSlot(for: UUID(), preferring: 1, now: fixedClock(now))
        guard case .freeSlot(3) = decision else {
            Issue.record("expected freeSlot(3), got \(decision)")
            return
        }
    }

    @Test("nil preference returns lowest free slot")
    func nilPreference() {
        let now = Date()
        // slots 1, 2, 3 occupied; no preference → expect 4
        let occupied = (1...3).map { activeSlot(number: $0, lastActiveDate: now.addingTimeInterval(-1)) }
        let table = SlotTable(slots: occupied)
        let decision = table.claimSlot(for: UUID(), preferring: nil, now: fixedClock(now))
        guard case .freeSlot(4) = decision else {
            Issue.record("expected freeSlot(4), got \(decision)")
            return
        }
    }
}
