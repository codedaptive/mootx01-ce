import Foundation
import GeniusLocusKitTestSupport
import LocusKit
import os
import Testing
@testable import GeniusLocusKit

extension FactExtractionDutyTests {
    @Test("lattice count gives way inside the source walk")
    func latticeScoreOwedCountGivesWay() async throws {
        let (kit, handle) = try await openEstate(owner: "lattice-status-give-way")
        try await activateCountTestLatticeScorer(kit, handle)
        _ = try await capture(kit, handle, content: "A circuit analysis note.")
        let result = try await kit.latticeScoreOwedCount(handle, until: { false })
        #expect(result == nil)
        try await kit.close(handle)
    }

    @Test("lattice debt gives way inside the source walk")
    func latticeScoreCountDutyDebtGivesWay() async throws {
        let (kit, handle) = try await openEstate(owner: "lattice-count-give-way")
        try await activateCountTestLatticeScorer(kit, handle)
        _ = try await capture(kit, handle, content: "A circuit analysis note.")
        let gate = kit.foregroundGate
        let calls = OSAllocatedUnfairLock<Int>(initialState: 0)
        let result = try await ForegroundGate.$dutyCountProbe.withValue({
            let count = calls.withLock { value in value += 1; return value }
            if count == 1 { gate.enter() }
        }) {
            try await kit.countDutyDebt(.latticeScore, in: handle, now: now)
        }
        #expect(result == nil)
        #expect(calls.withLock { $0 } == 1)
        if calls.withLock({ $0 }) > 0 { gate.leave() }
        try await kit.close(handle)
    }

    @Test("a lattice duty batch gives way before each source's scorer call")
    func latticeScoreBatchGivesWayBeforeEachSource() async throws {
        let (kit, handle) = try await factOffEstate(migrated: false)
        let first = try await factOffCapture(kit, handle)
        let second = try await factOffCapture(kit, handle, content: "A resistor network note.")
        try await activateFactOffScorer(kit, handle)
        #expect(try await kit.enqueueDuty(.latticeScore, in: handle, now: factOffNow))
        let gate = kit.foregroundGate
        let calls = OSAllocatedUnfairLock<Int>(initialState: 0)
        let report = try await ForegroundGate.$dutyCountProbe.withValue({
            let count = calls.withLock { value in value += 1; return value }
            if count == 2 { gate.enter() }
        }) {
            try await kit.drainDuty(.latticeScore, in: handle, now: factOffNow)
        }
        #expect(report.unitsPaid == 1)
        #expect(calls.withLock { $0 } == 2)
        if calls.withLock({ $0 }) >= 2 { gate.leave() }
        let scores = try await kit.reviewActiveLatticeScores(handle, sourceIDs: [first.id, second.id])
        #expect(scores.count == 1)
        try await kit.close(handle)
    }

    @Test("fact extraction status gives way inside the source walk")
    func factExtractionWorkStatusGivesWay() async throws {
        let (kit, handle) = try await openEstate(owner: "fact-status-give-way")
        _ = try await activateTwoWindowExtractor(kit, handle, recipe: "fact-status-give-way")
        _ = try await capture(kit, handle, content: "Jack's birthday is June 20th.")
        let result = try await kit.factExtractionWorkStatus(handle, now: now, until: { false })
        #expect(result == nil)
        try await kit.close(handle)
    }

    @Test("fact extraction debt gives way inside the source walk")
    func factExtractionCountDutyDebtGivesWay() async throws {
        let (kit, handle) = try await openEstate(owner: "fact-count-give-way")
        _ = try await activateTwoWindowExtractor(kit, handle, recipe: "fact-count-give-way")
        _ = try await capture(kit, handle, content: "Jack's birthday is June 20th.")
        let gate = kit.foregroundGate
        let calls = OSAllocatedUnfairLock<Int>(initialState: 0)
        let result = try await ForegroundGate.$dutyCountProbe.withValue({
            let count = calls.withLock { value in value += 1; return value }
            if count == 1 { gate.enter() }
        }) {
            try await kit.countDutyDebt(.factExtraction, in: handle, now: now)
        }
        #expect(result == nil)
        #expect(calls.withLock { $0 } == 1)
        let census = try #require(await kit.dutyCensusByHandle[handle])
        #expect(census.dirty.contains(.factExtraction))
        #expect(census.counts[.factExtraction] == nil)
        #expect(census.readings[.factExtraction] == nil)
        if calls.withLock({ $0 }) > 0 { gate.leave() }
        try await kit.close(handle)
    }
}
