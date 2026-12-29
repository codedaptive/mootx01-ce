// FactExtractionDutyTests+SourceWork.swift
// FactExtractionDutyTests: expunge, source-exact chunking, work status and the fair cursor (suite declared in FactExtractionDutyTests.swift).

import FactExtractionKit
import FactExtractionKitProviders
import Foundation
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import QueueKit
import SubstrateTypes
import Testing
@_spi(Testing) @testable import GeniusLocusKit

extension FactExtractionDutyTests {
    /// F6: a checkpoint that carries STAGED, UNPUBLISHED grounded-fact
    /// evidence (`state.candidates` non-empty, `readyToPublish == false`
    /// because more chunks remain) must not survive an expunge of its
    /// source. Before the fix, expunge never touched the fact-extraction
    /// checkpoint stream at all — the debt scan that would otherwise
    /// revisit and settle it excludes tombstoned drawers, so the retained
    /// row (and the evidence quotes inside it) would have stayed forever
    /// with no future pass ever looking at it again.
    @Test("expunge deletes a staged, unpublished fact-extraction checkpoint")
    func expungeDeletesStagedCheckpoint() async throws {
        let (kit, handle) = try await openEstate(owner: "fact-expunge-checkpoint")
        let factText = "Jack's birthday is June 20th."
        let tail = String(repeating: "é😀 trailing filler content. ", count: 40)
        let source = factText + tail
        let drawer = try await capture(kit, handle, content: source)
        let model = FactExtractorModelSpec(
            providerID: "test-provider", modelID: "nuextract-test",
            modelVersion: "q8", schemaVersion: "kgfact-extraction-v1",
            extractorKind: .specializedModel, maximumInputCharacters: 700,
            maximumFactsPerSource: 8)
        let extractor = ClosureFactExtractor(spec: model) { request in
            let candidates = request.sourceText.contains(factText) ? [FactCandidate(
                subject: "Jack", predicate: "birthday", object: "June 20th",
                evidenceQuote: factText, confidence: 0.97)] : []
            return FactExtractionResponse(
                sourceDigest: request.sourceDigest,
                providerID: model.providerID, modelID: model.modelID,
                modelVersion: model.modelVersion, schemaVersion: model.schemaVersion,
                candidates: candidates)
        }
        _ = try await kit.activateFactExtractor(
            extractor, recipeID: "nuextract-expunge-checkpoint-v1", for: handle)

        let report = try await kit.runFactExtractionBatch(handle, now: now)
        #expect(report.chunksProcessed == 1, "precondition: only the first chunk ran this batch")
        #expect(try await kit.estate(for: handle).getDrawers(ids: [drawer.id]).first?.areFactsExtracted == false,
            "precondition: not yet published — more chunks remain, so the checkpoint stays partial")

        let checkpoints = try await kit.factCheckpoints(handle)
        let checkpointID = GeniusLocusKit.factWorkID(drawer.id)
        let stream = GeniusLocusKit.factWorkStream
        let stagedPayload = try #require(
            try await checkpoints.read(id: checkpointID, stream: stream),
            "precondition: a checkpoint row exists for this source")
        let staged = try JSONDecoder().decode(FactExtractionProgress.self, from: stagedPayload)
        #expect(!staged.candidates.isEmpty, "precondition: the checkpoint holds a staged, unpublished candidate")

        _ = try await kit.expunge(handle, ExpungeFrame(
            rowID: drawer.id, reason: "F6 test expunge", confirmation: true), now: now)

        #expect(try await checkpoints.read(id: checkpointID, stream: stream) == nil,
            "expunge must delete the retained checkpoint, not leave the staged evidence forever")
    }

    @Test("source-exact chunking reaches a fact beyond the first model window")
    func extractsTailFactFromOriginalBody() async throws {
        let (kit, handle) = try await openEstate(owner: "fact-original-body")
        let factText = "Jack's birthday is June 20th."
        let prefix = String(repeating: "é😀 Background material. ", count: 40)
        let source = prefix + factText
        let drawer = try await capture(kit, handle, content: source)
        let model = FactExtractorModelSpec(
            providerID: "test-provider", modelID: "nuextract-test",
            modelVersion: "q8", schemaVersion: "kgfact-extraction-v1",
            extractorKind: .specializedModel, maximumInputCharacters: 700,
            maximumFactsPerSource: 8)
        let extractor = ClosureFactExtractor(spec: model) { request in
            let candidates = request.sourceText.contains(factText) ? [FactCandidate(
                subject: "Jack", predicate: "birthday", object: "June 20th",
                evidenceQuote: factText, confidence: 0.97)] : []
            return FactExtractionResponse(
                sourceDigest: request.sourceDigest,
                providerID: model.providerID, modelID: model.modelID,
                modelVersion: model.modelVersion, schemaVersion: model.schemaVersion,
                candidates: candidates)
        }
        _ = try await kit.activateFactExtractor(
            extractor, recipeID: "nuextract-original-body-v1", for: handle)

        let report = try await kit.runFactExtractionBatch(handle, now: now)
        #expect(report.completedSources == 0 && report.factsFiled == 0 && report.chunksProcessed == 1)
        #expect(try await kit.estate(for: handle).getDrawers(ids: [drawer.id]).first?.areFactsExtracted == false)
        #expect(try await kit.payDutyUntilSettled(.factExtraction, in: handle, now: now).unitsPaid == 1)
        let fact = try #require(try await kit.estate(for: handle).allKGFacts().first)
        #expect(fact.sourceDrawerID == drawer.id)
        #expect(fact.evidenceQuote == factText)
        #expect(fact.evidenceStart == prefix.unicodeScalars.count)
        #expect(fact.evidenceStartUTF8Byte == prefix.utf8.count)
    }

    /// With no extractor registered and no preferred-worker configuration every owed source gets
    /// the same verdict, so the status counts them from the debt aggregate. The answer must equal
    /// what visiting each owed source (paging the debt) reports.
    @Test("status without an extractor blocks exactly the owed sources")
    func statusWithoutExtractorBlocksExactlyTheOwedSources() async throws {
        let (kit, handle) = try await openEstate(owner: "fact-status-count")
        var ids: [String] = []
        for n in 0..<5 { ids.append(try await capture(kit, handle, content: "Person \(n) likes tea number \(n).").id) }
        let estate = try await kit.estate(for: handle)
        _ = try await estate.setFactsExtracted(drawerId: ids[0], now: now)
        var paged = 0, cursor: String?
        while true {
            let page = try await estate.factExtractionDebtBatch(limit: 2, afterDrawerID: cursor)
            if page.isEmpty { break }
            cursor = page.last?.id; paged += page.count
        }
        #expect(paged == 4)
        let status = try await kit.factExtractionWorkStatus(handle, now: Date(timeIntervalSince1970: 1_800_000_000))
        #expect(status.blocked == paged && status.runnable == 0 && status.waitingResource == 0)
    }

    @Test("stale recipe cannot publish; blocked head does not starve later sources")
    func staleRecipeAndFairCursor() async throws {
        let (kit, handle) = try await openEstate(owner: "fact-fencing")
        let a = try await capture(kit, handle, content: "Jack's birthday is June 20th.")
        let b = try await capture(kit, handle, content: "Bob's birthday is July 4th.")
        let firstID = [a.id, b.id].sorted()[0]
        let model = spec()
        let empty = ClosureFactExtractor(spec: model) { request in
            FactExtractionResponse(sourceDigest: request.sourceDigest,
                providerID: model.providerID, modelID: model.modelID,
                modelVersion: model.modelVersion, schemaVersion: model.schemaVersion, candidates: [])
        }
        _ = try await kit.activateFactExtractor(empty, recipeID: "old", for: handle)
        let stale = try #require(try await kit.prepareFactExtractionBatch(handle, limit: 2, now: now))
        let blocked = ClosureFactExtractor(spec: model) { request in
            if request.sourceID == firstID { throw FactExtractionError.unavailable("model unavailable") }
            return try await empty.extract(request)
        }
        _ = try await kit.activateFactExtractor(blocked, recipeID: "new", for: handle)
        #expect(try await stale.run().completedSources == 0)
        let estate = try await kit.estate(for: handle)
        #expect(try await estate.countFactExtractionDebt() == 2)
        #expect(try await kit.runFactExtractionBatch(handle, limit: 1, now: now).failedSources == 1)
        #expect(try await kit.runFactExtractionBatch(handle, limit: 1, now: now).completedSources == 1)
        let status = try await kit.factExtractionWorkStatus(handle, now: now)
        #expect(status.blocked == 1 && status.runnable == 0 && status.completedEmpty == 1)
    }
}
