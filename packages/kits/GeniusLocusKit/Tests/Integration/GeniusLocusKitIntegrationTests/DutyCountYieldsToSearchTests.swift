import Foundation
import GeniusLocusKitTestSupport
import LocusKit
import os
import Testing
@testable import GeniusLocusKit

@Suite("Duty counts yield to foreground search")
struct DutyCountYieldsToSearchTests {
    enum Case: String, CaseIterable {
        case busyAtEntry, chestRebin, anomalySweep, roomTopics, wingLexicon
    }

    @Test("a duty count stands down for foreground work", arguments: Case.allCases)
    func dutyCountYieldsToSearch(_ row: Case) async throws {
        let now = Date(timeIntervalSince1970: 1_800_000_000)
        let (kit, handle) = try await openBareEstate()
        var needleID = ""
        for index in 0..<200 {
            let drawer = try await kit.capture(handle, CaptureFrame(
                content: index == 0 ? "quartzneedle garden" : "ordinary garden \(index)",
                channel: .typed, room: "room-\(index)", latticeAnchor: .udc("000"),
                addedBy: "duty-count-test", embeddingModelID: "test-model-v1", wing: "one"), now: now)
            if index == 0 { needleID = drawer.id }
        }
        if row == .chestRebin || row == .roomTopics || row == .wingLexicon {
            let corpus = try await attachedCorpus(kit, handle, models: [.deterministic])
            if row == .chestRebin { try await corpus.indexContent(id: needleID, now: now) }
            try await kit.registerCorpus(corpus, for: handle)
        }
        let gate = kit.foregroundGate
        let calls = OSAllocatedUnfairLock<Int>(initialState: 0)
        if row == .busyAtEntry {
            let before = await kit.dutyCensusByHandle[handle]
            gate.enter()
            defer { gate.leave() }
            let queued = try await ForegroundGate.$dutyCountProbe.withValue({ calls.withLock { $0 += 1 } }) {
                try await kit.enqueueDuty(.chestRebin, in: handle, now: now)
            }
            #expect(queued == false)
            #expect(try await kit.dutyDebt(.chestRebin, in: handle, now: now) == 0)
            let after = await kit.dutyCensusByHandle[handle]
            #expect(after?.cursor == before?.cursor)
            #expect(after?.dirty == before?.dirty)
            #expect(after?.counts == before?.counts)
            #expect(after?.readings == before?.readings)
            #expect(calls.withLock { $0 } == 0)
            try await kit.close(handle)
            return
        }
        var previous: DutyCensusReading?
        if row == .chestRebin {
            #expect(try await kit.dutyDebt(.chestRebin, in: handle, now: now) == 0)
            previous = try #require(await kit.dutyCensusByHandle[handle]?.readings[.chestRebin])
            _ = try await kit.capture(handle, CaptureFrame(
                content: "another garden note", channel: .typed, room: "room-0", latticeAnchor: .udc("000"),
                addedBy: "duty-count-test", embeddingModelID: "test-model-v1", wing: "one"),
                now: now.addingTimeInterval(1))
        }
        let kind: DutyKind = switch row {
        case .busyAtEntry, .chestRebin: .chestRebin
        case .anomalySweep: .anomalySweep
        case .roomTopics: .roomTopics
        case .wingLexicon: .wingLexicon
        }
        defer { if calls.withLock({ $0 }) > 0 { gate.leave() } }
        let answer: Int = try await ForegroundGate.$dutyCountProbe.withValue({
            let count = calls.withLock { value in value += 1; return value }
            if count == 1 { gate.enter() }
        }) {
            if row == .chestRebin {
                return try await kit.enqueueDuty(kind, in: handle, now: now.addingTimeInterval(2)) ? 1 : 0
            }
            return try await kit.dutyDebt(kind, in: handle, now: now.addingTimeInterval(2))
        }
        #expect(answer == 0)
        try #require(calls.withLock { $0 } == 1)
        #expect(gate.isBusy)
        let census = try #require(await kit.dutyCensusByHandle[handle])
        #expect(census.dirty.contains(kind))
        if row == .chestRebin {
            #expect(census.readings[kind] == previous)
            #expect(census.counts[kind] == 0)
            let request = GLKRecallRequest(
                frame: RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .structured, ordering: .byEventTimeDesc),
                mode: .unionBest, scoring: .rrf, limit: 10, fallback: .failClosed,
                queryText: "quartzneedle", origin: .internal)
            let result = try await kit.recall(handle, request, now: now.addingTimeInterval(3))
            #expect(result.hits.contains { $0.id == needleID })
        } else {
            #expect(census.readings[kind] == nil)
            #expect(census.counts[kind] == nil)
            if row == .roomTopics || row == .wingLexicon { #expect(census.owedScopes[kind] == nil) }
        }
        if row == .anomalySweep {
            gate.leave()
            calls.withLock { $0 = 0 }
            #expect(try await kit.dutyDebt(kind, in: handle, now: now.addingTimeInterval(3)) == 200)
        }
        try await kit.close(handle)
    }

    @Test("a rebin batch gives way before each room", arguments: [(1, 0, 2), (2, 1, 1)])
    func chestRebinBatchGivesWay(probe: Int, expectedPaid: Int, expectedDebt: Int) async throws {
        let now = Date(timeIntervalSince1970: 1_800_000_000)
        let (kit, handle) = try await openBareEstate()
        let estate = try await kit.estate(for: handle)
        _ = try await estate.captureBatch((0..<1000).map { index in
            CaptureFrame(content: "garden note \(index)", channel: .typed, room: index < 500 ? "chest-a" : "chest-b",
                         latticeAnchor: .udc("000"), addedBy: "duty-count-test",
                         embeddingModelID: "test-model-v1", wing: "one")
        }, now: now)
        #expect(try await kit.dutyDebt(.chestRebin, in: handle, now: now.addingTimeInterval(60)) == 2)
        let gate = kit.foregroundGate
        let calls = OSAllocatedUnfairLock<Int>(initialState: 0)
        let paid = try await ForegroundGate.$dutyCountProbe.withValue({
            let count = calls.withLock { value in value += 1; return value }
            if count == probe { gate.enter() }
        }) {
            try await kit.runChestRebinBatch(handle, limit: 2, now: now.addingTimeInterval(120))
        }
        #expect(paid == expectedPaid)
        try #require(calls.withLock { $0 } == probe)
        #expect(try #require(await kit.dutyCensusByHandle[handle]).dirty.contains(.chestRebin))
        gate.leave()
        #expect(try await kit.dutyDebt(.chestRebin, in: handle, now: now.addingTimeInterval(121)) == expectedDebt)
        try await kit.close(handle)
    }

    @Test("an empty rebin batch keeps its clean census without recounting")
    func emptyRebinKeepsCensus() async throws {
        let now = Date(timeIntervalSince1970: 1_800_000_000)
        let (kit, handle) = try await openBareEstate()
        _ = try await kit.capture(handle, CaptureFrame(
            content: "a garden note", channel: .typed, room: "room", latticeAnchor: .udc("000"),
            addedBy: "duty-count-test", embeddingModelID: "test-model-v1"), now: now)
        #expect(try await kit.dutyDebt(.chestRebin, in: handle, now: now.addingTimeInterval(0.001)) == 0)
        let calls = OSAllocatedUnfairLock<Int>(initialState: 0)
        let paid = try await ForegroundGate.$dutyCountProbe.withValue({ calls.withLock { $0 += 1 } }) {
            try await kit.runChestRebinBatch(handle, limit: 1, now: now.addingTimeInterval(60))
        }
        #expect(paid == 0)
        #expect(calls.withLock { $0 } == 0)
        let census = try #require(await kit.dutyCensusByHandle[handle])
        #expect(!census.dirty.contains(.chestRebin))
        #expect(census.counts[.chestRebin] == 0)
        try await kit.close(handle)
    }

    @Test("only a paying drain invalidates the recall generation", arguments: [false, true])
    func drainRecallGeneration(paying: Bool) async throws {
        let now = Date(timeIntervalSince1970: 1_800_000_000)
        let (kit, handle) = try await openBareEstate()
        if paying {
            let estate = try await kit.estate(for: handle)
            _ = try await estate.captureBatch((0..<500).map { index in
                CaptureFrame(content: "garden note \(index)", channel: .typed, room: "capacity-room",
                             latticeAnchor: .udc("000"), addedBy: "duty-count-test",
                             embeddingModelID: "test-model-v1", wing: "one")
            }, now: now)
            #expect(try await kit.enqueueDuty(.chestRebin, in: handle, now: now.addingTimeInterval(1)))
        }
        let generation = await kit.recallGeneration(of: handle)
        let report = try await kit.drainDuty(.chestRebin, in: handle, now: now.addingTimeInterval(60))
        let after = await kit.recallGeneration(of: handle)
        if paying {
            #expect(report.unitsPaid == 1)
            #expect(after > generation)
        } else {
            #expect(report.unitsPaid == 0)
            #expect(after == generation)
        }
        try await kit.close(handle)
    }
}
