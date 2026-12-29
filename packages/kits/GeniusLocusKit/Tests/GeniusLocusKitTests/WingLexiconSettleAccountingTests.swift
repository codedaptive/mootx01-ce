// WingLexiconSettleAccountingTests.swift
// The wing-lexicon settle loop's paid and remaining-debt accounting over one wing.

import Testing
import Foundation
import LocusKit
import CorpusKitProviders
import PersistenceKit
import PersistenceKitInMemory
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

@Suite("Wing-lexicon settle accounting")
struct WingLexiconSettleAccountingTests {
    private func openWing(_ texts: [String]) async throws -> (GeniusLocusKit, EstateHandle) {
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
        return (kit, handle)
    }

    @Test("the settle loop's remaining debt drops to zero after the wing is rebuilt")
    func remainingDebtDropsAfterRebuild() async throws {
        let (kit, handle) = try await openWing(["the api timeout is thirty seconds", "the api retries twice on timeout",
                                                "grocery list apples and oranges", "the retry policy waits one second"])
        let owedBefore = try await kit.dutyDebt(.wingLexicon, in: handle, now: fixedReferenceTime)
        #expect(owedBefore == 1, "one wing with four admitted drawers is owed a lexicon")

        let reports = Reports()
        let paid = try await kit.payDutyUntilSettled(.wingLexicon, in: handle, now: fixedReferenceTime) { report in
            reports.append(report)
        }.unitsPaid
        let seen = reports.all
        #expect(paid == 1, "one wing is rebuilt once; got \(paid) from \(seen)")
        #expect(seen.count == 1, "one paid batch settles the wing; got \(seen)")
        #expect(seen.last?.remainingDebt == 0, "after the rebuild nothing is owed; got \(seen)")
        #expect(try await kit.dutyDebt(.wingLexicon, in: handle, now: fixedReferenceTime) == 0)
    }

    private final class Reports: @unchecked Sendable {
        private var storage: [DutyDrainReport] = []
        private let lock = NSLock()
        func append(_ report: DutyDrainReport) { lock.lock(); storage.append(report); lock.unlock() }
        var all: [DutyDrainReport] { lock.lock(); defer { lock.unlock() }; return storage }
    }
}
