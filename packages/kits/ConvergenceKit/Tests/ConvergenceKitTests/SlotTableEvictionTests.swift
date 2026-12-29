import Testing
import Foundation
import ConvergenceKit
import SubstrateTypes

// MARK: - Eviction tests

@Suite("SlotTable: eviction candidate")
struct SlotTableEvictionTests {

    @Test("long-inactive slot selected as eviction candidate")
    func longInactiveEviction() {
        let now = Date()
        let recentDate = now.addingTimeInterval(-60)  // 1 minute ago — well inside window
        // 14 recently-active slots; slot 9 long-inactive (35 days)
        var slots = (1...15).filter { $0 != 9 }
            .map { activeSlot(number: $0, lastActiveDate: recentDate) }
        let oldDate = now.addingTimeInterval(-(35 * 24 * 60 * 60))
        slots.append(activeSlot(number: 9, lastActiveDate: oldDate))

        let table = SlotTable(slots: slots)
        let decision = table.claimSlot(for: UUID(), preferring: nil, now: fixedClock(now))
        guard case .evictionCandidate(let candidate) = decision else {
            Issue.record("expected evictionCandidate, got \(decision)")
            return
        }
        #expect(candidate.slot == 9)
    }

    @Test("oldest long-inactive slot chosen when multiple qualify")
    func oldestInactiveWins() {
        let now = Date()
        let recentDate = now.addingTimeInterval(-60)
        // slots 5 and 8 are both long-inactive; slot 5 is older
        var slots = (1...15).filter { $0 != 5 && $0 != 8 }
            .map { activeSlot(number: $0, lastActiveDate: recentDate) }
        let oldest = now.addingTimeInterval(-(40 * 24 * 60 * 60))
        let older  = now.addingTimeInterval(-(32 * 24 * 60 * 60))
        slots.append(activeSlot(number: 5, lastActiveDate: oldest))
        slots.append(activeSlot(number: 8, lastActiveDate: older))

        let table = SlotTable(slots: slots)
        let decision = table.claimSlot(for: UUID(), preferring: nil, now: fixedClock(now))
        guard case .evictionCandidate(let candidate) = decision else {
            Issue.record("expected evictionCandidate, got \(decision)")
            return
        }
        #expect(candidate.slot == 5, "oldest-inactive slot (5) should be preferred over 8")
    }

    @Test("ghost fast-path: never-heartbeated slot past ghost window is evictable")
    func ghostFastPath() {
        let now = Date()
        let recentDate = now.addingTimeInterval(-60)
        // 14 recently-active slots; slot 3 is a ghost (never heartbeated, 2 hours old)
        var slots = (1...15).filter { $0 != 3 }
            .map { activeSlot(number: $0, lastActiveDate: recentDate) }
        let twoHoursAgo = now.addingTimeInterval(-(2 * 60 * 60))
        slots.append(ghostSlot(number: 3, claimedAt: twoHoursAgo))

        let table = SlotTable(slots: slots)
        let decision = table.claimSlot(for: UUID(), preferring: nil, now: fixedClock(now))
        guard case .evictionCandidate(let candidate) = decision else {
            Issue.record("expected evictionCandidate (ghost fast-path), got \(decision)")
            return
        }
        #expect(candidate.slot == 3)
        #expect(candidate.lastActiveHLC == HLC.zero, "ghost slot must have HLC.zero")
    }

    @Test("ghost inside window is not yet evictable → exhausted")
    func ghostInsideWindow() {
        let now = Date()
        let recentDate = now.addingTimeInterval(-60)
        // 14 recently-active; slot 3 is a ghost but only 30 minutes old (inside 1h window)
        var slots = (1...15).filter { $0 != 3 }
            .map { activeSlot(number: $0, lastActiveDate: recentDate) }
        let thirtyMinutesAgo = now.addingTimeInterval(-(30 * 60))
        slots.append(ghostSlot(number: 3, claimedAt: thirtyMinutesAgo))

        let table = SlotTable(slots: slots)
        let decision = table.claimSlot(for: UUID(), preferring: nil, now: fixedClock(now))
        guard case .exhausted = decision else {
            Issue.record("expected exhausted (ghost inside window), got \(decision)")
            return
        }
    }

    @Test("ghost fast-path takes priority over long-inactive")
    func ghostBeforeLongInactive() {
        let now = Date()
        let recentDate = now.addingTimeInterval(-60)
        // slot 2: long-inactive (35 days), slot 7: ghost 2 hours old
        var slots = (1...15).filter { $0 != 2 && $0 != 7 }
            .map { activeSlot(number: $0, lastActiveDate: recentDate) }
        let oldDate = now.addingTimeInterval(-(35 * 24 * 60 * 60))
        slots.append(activeSlot(number: 2, lastActiveDate: oldDate))
        slots.append(ghostSlot(number: 7, claimedAt: now.addingTimeInterval(-(2 * 60 * 60))))

        let table = SlotTable(slots: slots)
        let decision = table.claimSlot(for: UUID(), preferring: nil, now: fixedClock(now))
        guard case .evictionCandidate(let candidate) = decision else {
            Issue.record("expected evictionCandidate, got \(decision)")
            return
        }
        // Ghost fast-path wins over long-inactive
        #expect(candidate.slot == 7, "ghost fast-path (slot 7) should win over long-inactive (slot 2)")
        #expect(candidate.lastActiveHLC == HLC.zero)
    }
}
