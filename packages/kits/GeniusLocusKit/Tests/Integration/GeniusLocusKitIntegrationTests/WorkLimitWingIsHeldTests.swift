import Testing
import Foundation
import LocusKit
import CorpusKit
import CorpusKitProviders
import PersistenceKit
import PersistenceKitInMemory
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

@Suite("Wing-lexicon work-limit hold")
struct WorkLimitWingIsHeldTests {
    private func openWing(_ texts: [String]) async throws -> (GeniusLocusKit, EstateHandle, CorpusContentEngine) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "lexicon-settle-owner")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let handle = try await kit.open(storage: storage, owner: owner, now: fixedReferenceTime)
        let corpus = try await attachedCorpus(kit, handle, models: [.deterministic])
        try await storage.migrate(to: WingLexiconStore.payloadSchemaDeclaration)
        try await kit.registerCorpus(corpus, for: handle)
        for text in texts {
            let frame = CaptureFrame(content: text, channel: .typed, room: "lexicon-settle-tests",
                                     latticeAnchor: .udc("000"), addedBy: "lexicon-settle-tests",
                                     embeddingModelID: "test-model-v1")
            let drawer = try await kit.capture(handle, frame, now: fixedReferenceTime)
            try await corpus.indexContent(id: drawer.id, now: fixedReferenceTime)
        }
        return (kit, handle, corpus)
    }

    @Test("a content change makes a work-limit wing payable and retries at the new revision")
    func contentChangeRetriesHeldWing() async throws {
        let (kit, handle, corpus) = try await openWing((1...3).map { "doc\($0) " + String(repeating: "a ", count: 130_000) })
        let now = fixedReferenceTime
        #expect(try await kit.enqueueDuty(.wingLexicon, in: handle, now: now))
        _ = try await kit.drainDuty(.wingLexicon, in: handle, now: now)
        let wingID = try #require(await kit.dutyCensusByHandle[handle]?.owedScopes[.wingLexicon]?.first)
        let firstHold = try #require(await kit.dutyCensusByHandle[handle]?.wingLexiconHolds[wingID])
        #expect(firstHold.budget == 4_096)
        #expect(try await kit.dutyDebtStatus(.wingLexicon, in: handle, now: now)
            == DutyDebtStatus(owed: 1, payable: 0, stopReason: nil))

        await kit.dutyBatchRan(.wingLexicon, in: handle)
        let retryTime = now.addingTimeInterval(60)
        let frame = CaptureFrame(content: "doc4 " + String(repeating: "a ", count: 130_000),
                                 channel: .typed, room: "lexicon-settle-tests",
                                 latticeAnchor: .udc("000"), addedBy: "lexicon-settle-tests",
                                 embeddingModelID: "test-model-v1")
        let drawer = try await kit.capture(handle, frame, now: retryTime)
        try await corpus.indexContent(id: drawer.id, now: retryTime)
        try #require(await kit.dutyDebtStatus(.wingLexicon, in: handle, now: retryTime)
            == DutyDebtStatus(owed: 1, payable: 1, stopReason: nil))
        #expect(try await kit.enqueueDuty(.wingLexicon, in: handle, now: retryTime))
        _ = try await kit.drainDuty(.wingLexicon, in: handle, now: retryTime)
        let newHold = try #require(await kit.dutyCensusByHandle[handle]?.wingLexiconHolds[wingID])
        #expect(newHold.revision != firstHold.revision)
        #expect(newHold.budget == 4_096)
    }

    @Test("a work-limit wing is held refused: the drain does not throw, a fresh count keeps the hold, a budget change retries it")
    func workLimitWingIsHeld() async throws {
        let (kit, handle, _) = try await openWing((1...3).map { "doc\($0) " + String(repeating: "a ", count: 130_000) })
        let now = fixedReferenceTime
        #expect(try await kit.enqueueDuty(.wingLexicon, in: handle, now: now))
        let first = try await kit.drainDuty(.wingLexicon, in: handle, now: now)
        #expect([first.unitsPaid, first.remainingDebt] == [0, 1] as [Int])
        let wingID = try #require(await kit.dutyCensusByHandle[handle]?.owedScopes[.wingLexicon]?.first)
        let held = try #require(await kit.dutyCensusByHandle[handle]?.wingLexiconHolds[wingID])
        #expect(held.budget == 4_096)
        #expect(try await kit.dutyDebtStatus(.wingLexicon, in: handle, now: now)
            == DutyDebtStatus(owed: 1, payable: 0, stopReason: nil))

        await kit.dutyBatchRan(.wingLexicon, in: handle)
        let afterFirstBackOff = now.addingTimeInterval(60)
        #expect(try await kit.enqueueDuty(.wingLexicon, in: handle, now: afterFirstBackOff))
        let second = try await kit.drainDuty(.wingLexicon, in: handle, now: afterFirstBackOff)
        #expect([second.unitsPaid, second.remainingDebt] == [0, 1] as [Int])
        #expect(await kit.dutyCensusByHandle[handle]?.wingLexiconHolds[wingID] == held)

        await kit.setWingLexiconBudgetForTests(5)
        #expect(try await kit.dutyDebtStatus(.wingLexicon, in: handle, now: now)
            == DutyDebtStatus(owed: 1, payable: 1, stopReason: nil))
        let afterSecondBackOff = afterFirstBackOff.addingTimeInterval(120)
        #expect(try await kit.enqueueDuty(.wingLexicon, in: handle, now: afterSecondBackOff))
        _ = try await kit.drainDuty(.wingLexicon, in: handle, now: afterSecondBackOff)
        #expect(await kit.dutyCensusByHandle[handle]?.wingLexiconHolds[wingID]
            == WingLexiconHold(revision: held.revision, budget: 5))
    }
}
