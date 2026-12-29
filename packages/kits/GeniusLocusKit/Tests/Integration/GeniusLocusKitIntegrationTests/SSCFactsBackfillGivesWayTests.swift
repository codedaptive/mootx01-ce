import Foundation
import GeniusLocusKitTestSupport
import LocusKit
import os
import Testing
@testable import GeniusLocusKit

@Suite("SSC facts backfill and foreground work")
struct SSCFactsBackfillGivesWayTests {
    @Test("duty gives way and inline backfill ignores foreground work", arguments: [false, true])
    func factsBackfillForeground(inline: Bool) async throws {
        let now = Date(timeIntervalSince1970: 1_800_000_000)
        let (kit, handle) = try await openBareEstate()
        let estate = try await kit.estate(for: handle)
        var ids: [String] = []
        for content in ["Sanjay loves painting in Brazil and runs marathons in Rio.",
                        "Priya reviewed the Geneva contract with Sarah."] {
            let drawer = try await kit.capture(handle, CaptureFrame(
                content: content, channel: .typed, room: "backfill", latticeAnchor: .udc("000"),
                addedBy: "ssc-backfill-test", embeddingModelID: "test-model-v1"), now: now)
            ids.append(drawer.id)
            _ = try await estate.setSSCFacts(nil, for: drawer.id, now: now)
        }
        if !inline {
            try #require(try await kit.enqueueDuty(.factsBackfill, in: handle, now: now))
        }
        let gate = kit.foregroundGate
        let calls = OSAllocatedUnfairLock<Int>(initialState: 0)
        if inline { gate.enter() }
        let paid = try await ForegroundGate.$dutyCountProbe.withValue({
            let count = calls.withLock { value in value += 1; return value }
            if !inline && count == 1 { gate.enter() }
        }) {
            if inline { return try await kit.backfillSSCFacts(handle: handle, now: now) }
            let report = try await kit.drainDuty(.factsBackfill, in: handle, now: now)
            #expect(report.jobsRun == 1)
            return report.unitsPaid
        }
        if inline {
            #expect(paid == 2)
            #expect(calls.withLock { $0 } == 0)
            let rows = try await estate.getDrawers(ids: ids)
            #expect(rows.count == 2)
            #expect(rows.allSatisfy { $0.sscFacts != nil })
            gate.leave()
        } else {
            #expect(paid == 0)
            #expect(calls.withLock { $0 } == 1)
            let rows = try await estate.getDrawers(ids: ids)
            #expect(rows.count == 2)
            #expect(rows.allSatisfy { $0.sscFacts == nil })
            if calls.withLock({ $0 }) > 0 { gate.leave() }
            try #require(try await kit.enqueueDuty(.factsBackfill, in: handle, now: now.addingTimeInterval(1)))
            let report = try await kit.drainDuty(.factsBackfill, in: handle, now: now.addingTimeInterval(1))
            #expect(report.unitsPaid == 2)
            let settled = try await estate.getDrawers(ids: ids)
            #expect(settled.count == 2)
            #expect(settled.allSatisfy { $0.sscFacts != nil })
        }
        try await kit.close(handle)
    }

    @Test("the duty pays one page per batch and the settle loop pays the rest")
    func factsBackfillPagePerBatch() async throws {
        let now = Date(timeIntervalSince1970: 1_800_000_000)
        let (kit, handle) = try await openBareEstate()
        let estate = try await kit.estate(for: handle)
        var ids: [String] = []
        for content in ["Sanjay loves painting in Brazil and runs marathons in Rio.",
                        "Priya reviewed the Geneva contract with Sarah.",
                        "Marco moved to Lisbon and teaches piano in Porto.",
                        "Aiko visited Kyoto with Hiro in April.",
                        "Lena signed the Berlin lease with Tomas."] {
            try #require(EnrichmentStage.facts(forContent: content) != nil)
            let drawer = try await kit.capture(handle, CaptureFrame(
                content: content, channel: .typed, room: "backfill", latticeAnchor: .udc("000"),
                addedBy: "ssc-backfill-test", embeddingModelID: "test-model-v1"), now: now)
            ids.append(drawer.id)
            _ = try await estate.setSSCFacts(nil, for: drawer.id, now: now)
        }
        try await GeniusLocusKit.$factsBackfillPageSize.withValue(2) {
            try #require(try await kit.enqueueDuty(.factsBackfill, in: handle, now: now))
            let first = try await kit.drainDuty(.factsBackfill, in: handle, now: now)
            #expect(first.unitsPaid == 2)
            #expect(first.remainingDebt == 1)
            let rest = try await kit.payDutyUntilSettled(.factsBackfill, in: handle, now: now.addingTimeInterval(1)).unitsPaid
            #expect(rest == 3)
            #expect(try await kit.dutyDebt(.factsBackfill, in: handle, now: now.addingTimeInterval(2)) == 0)
        }
        let rows = try await estate.getDrawers(ids: ids)
        #expect(rows.count == 5)
        #expect(rows.allSatisfy { $0.sscFacts != nil })
        try await kit.close(handle)
    }

    @Test("a gate entered after the page and before settle reports the cursor's held debt")
    func factsBackfillGateEnteredBeforeSettle() async throws {
        let now = Date(timeIntervalSince1970: 1_800_000_000)
        let (kit, handle) = try await openBareEstate()
        let estate = try await kit.estate(for: handle)
        for content in ["Sanjay loves painting in Brazil and runs marathons in Rio.",
                        "Priya reviewed the Geneva contract with Sarah.",
                        "Marco moved to Lisbon and teaches piano in Porto."] {
            try #require(EnrichmentStage.facts(forContent: content) != nil)
            let drawer = try await kit.capture(handle, CaptureFrame(
                content: content, channel: .typed, room: "backfill", latticeAnchor: .udc("000"),
                addedBy: "ssc-backfill-test", embeddingModelID: "test-model-v1"), now: now)
            _ = try await estate.setSSCFacts(nil, for: drawer.id, now: now)
        }
        let gate = kit.foregroundGate
        let settles = OSAllocatedUnfairLock<Int>(initialState: 0)
        let report = try await GeniusLocusKit.$factsBackfillPageSize.withValue(2) {
            try #require(try await kit.enqueueDuty(.factsBackfill, in: handle, now: now))
            return try await ForegroundGate.$dutySettleProbe.withValue({
                if settles.withLock({ value in value += 1; return value }) == 1 { gate.enter() }
            }) {
                try await kit.drainDuty(.factsBackfill, in: handle, now: now)
            }
        }
        if settles.withLock({ $0 }) > 0 { gate.leave() }
        #expect(settles.withLock { $0 } == 1)
        #expect(report.unitsPaid == 2)
        #expect(report.remainingDebt == 1)
        try await kit.close(handle)
    }

    @Test("a page that writes no facts takes no calm and the settle loop pays the owed pages after it")
    func factsBackfillPastAPageWithNothingOwed() async throws {
        let now = Date(timeIntervalSince1970: 1_800_000_000)
        let (kit, handle) = try await openBareEstate()
        let estate = try await kit.estate(for: handle)
        for content in ["Sanjay loves painting in Brazil and runs marathons in Rio.",
                        "Priya reviewed the Geneva contract with Sarah.",
                        "Marco moved to Lisbon and teaches piano in Porto.",
                        "Aiko visited Kyoto with Hiro in April.",
                        "Lena signed the Berlin lease with Tomas."] {
            try #require(EnrichmentStage.facts(forContent: content) != nil)
            _ = try await kit.capture(handle, CaptureFrame(
                content: content, channel: .typed, room: "backfill", latticeAnchor: .udc("000"),
                addedBy: "ssc-backfill-test", embeddingModelID: "test-model-v1"), now: now)
        }
        let walk = try await estate.activeDrawersAfter(id: nil, limit: 5)
        try #require(walk.count == 5)
        try #require(walk.prefix(2).allSatisfy { $0.sscFacts != nil })
        for drawer in walk.dropFirst(2) {
            _ = try await estate.setSSCFacts(nil, for: drawer.id, now: now)
        }
        let later = now.addingTimeInterval(60)
        try await GeniusLocusKit.$factsBackfillPageSize.withValue(2) {
            let paid = try await kit.payDutyUntilSettled(.factsBackfill, in: handle, now: later).unitsPaid
            #expect(paid == 3)
            #expect(try await kit.dutyDebt(.factsBackfill, in: handle, now: later.addingTimeInterval(1)) == 0)
        }
        let rows = try await estate.getDrawers(ids: walk.map(\.id))
        #expect(rows.count == 5)
        #expect(rows.allSatisfy { $0.sscFacts != nil })
        try await kit.close(handle)
    }
}
