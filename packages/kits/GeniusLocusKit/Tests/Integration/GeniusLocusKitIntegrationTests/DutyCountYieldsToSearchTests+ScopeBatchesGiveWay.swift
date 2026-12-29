import CorpusKitProviders
import Foundation
import GeniusLocusKitTestSupport
import LocusKit
import os
import PersistenceKit
import Testing
@testable import GeniusLocusKit

extension DutyCountYieldsToSearchTests {
    @Test("a scope batch gives way before its first scope", arguments: [DutyKind.roomTopics, .wingLexicon])
    func scopeBatchGivesWayBeforeFirstScope(_ kind: DutyKind) async throws {
        let now = Date(timeIntervalSince1970: 1_800_000_000)
        let (kit, handle) = try await openBareEstate()
        let corpus = try await attachedCorpus(kit, handle, models: [.deterministic])
        let storage = try #require(await kit.storages[handle])
        try await storage.migrate(to: WingLexiconStore.payloadSchemaDeclaration)
        try await kit.registerCorpus(corpus, for: handle)
        let frames = (0..<3).map { index in
            CaptureFrame(content: "harbour ferry tide crossing \(index)", channel: .typed, room: "notes",
                         latticeAnchor: .udc("100"), addedBy: "scope-batch-test",
                         embeddingModelID: "deterministic", wing: "harbour")
        }
        let drawers = try await kit.captureBatch(handle, frames, now: now)
        for drawer in drawers { try await corpus.indexContent(id: drawer.id, now: now) }
        let estate = try await kit.estate(for: handle)
        _ = try await estate.rebinRoom(wing: "harbour", room: "notes", now: now)
        _ = try await kit.dutyDebt(kind, in: handle, now: now)
        let owed = try await kit.dutyDebt(kind, in: handle, now: now)
        try #require(owed == 1)
        let census = try #require(await kit.dutyCensusByHandle[handle])
        #expect(!census.dirty.contains(kind))
        #expect(census.owedScopes[kind]?.count == 1)

        let gate = kit.foregroundGate
        let calls = OSAllocatedUnfairLock<Int>(initialState: 0)
        defer { if calls.withLock({ $0 }) > 0 { gate.leave() } }
        let gaveWay = try await ForegroundGate.$dutyCountProbe.withValue({
            let count = calls.withLock { value in value += 1; return value }
            if count == 1 { gate.enter() }
        }) {
            if kind == .roomTopics {
                return try await kit.runRoomTopicsBatch(handle, limit: 1, now: now).isEmpty
            }
            return try await kit.runWingLexiconBatch(handle, now: now) == 0
        }
        #expect(gaveWay)
        try #require(calls.withLock { $0 } == 1)
        #expect(try #require(await kit.dutyCensusByHandle[handle]).dirty.contains(kind))
        gate.leave()
        calls.withLock { $0 = 0 }
        #expect(try await kit.dutyDebt(kind, in: handle, now: now) == owed)
        try await kit.close(handle)
    }
}
