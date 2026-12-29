// FactExtractionDutyTests+Refusal.swift
// FactExtractionDutyTests: per-source refusal, refusal backoff and access changes between runs (suite declared in FactExtractionDutyTests.swift).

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
    @Test("a source re-graded during extraction is refused on its own; the rest of the batch publishes")
    func refusalIsPerSourceNotABatchStop() async throws {
        let (kit, handle) = try await openEstate(owner: "per-source-refusal")
        let birthdays = ["Jack's birthday is June 20th.": ("Jack", "June 20th"),
                         "Ann's birthday is May 2nd.": ("Ann", "May 2nd"),
                         "Bob's birthday is July 4th.": ("Bob", "July 4th")]
        var drawers: [Drawer] = []
        for text in birthdays.keys.sorted() { drawers.append(try await capture(kit, handle, content: text)) }
        // The duty walks sources in id order; the middle one is re-graded
        // while the model runs on it.
        let ordered = drawers.sorted { $0.id < $1.id }
        let middleID = ordered[1].id
        let latch = Latch()
        let model = spec()
        let extractor = ClosureFactExtractor(spec: model) { request in
            if request.sourceID == middleID, await latch.fire() {
                try await kit.mutate(handle, MutateFrame(rowID: middleID, kind: .correctTrust(.derived)), now: now)
            }
            let (subject, object) = birthdays[request.sourceText] ?? ("", "")
            return FactExtractionResponse(sourceDigest: request.sourceDigest,
                providerID: model.providerID, modelID: model.modelID,
                modelVersion: model.modelVersion, schemaVersion: model.schemaVersion,
                candidates: [FactCandidate(subject: subject, predicate: "birthday", object: object,
                    evidenceQuote: request.sourceText, confidence: 0.97, searchAliases: [])])
        }
        _ = try await kit.activateFactExtractor(extractor, recipeID: "per-source-refusal", for: handle)
        let report = try await kit.runFactExtractionBatch(handle, now: now)
        #expect(report.refusedSources == 1 && report.factsFiled == 2 && report.completedSources == 2)
        #expect(report.failedSources == 0)
        let estate = try await kit.estate(for: handle)
        #expect(try await estate.kgFacts(sourceDrawerIDEq: ordered[0].id).count == 1)
        #expect(try await estate.kgFacts(sourceDrawerIDEq: ordered[2].id).count == 1)
        #expect(try await estate.kgFacts(sourceDrawerIDEq: middleID).isEmpty)
        #expect(try await estate.getDrawers(ids: [middleID]).first?.areFactsExtracted == false)
        #expect(try await estate.countFactExtractionDebt() == 1, "the refused source still owes extraction")
        #expect(try await checkpointReason(kit, handle, sourceID: middleID) == FactPublicationRefusal.reason)
        let callsBeforeRetry = await latch.calls
        let retry = try await kit.runFactExtractionBatch(handle, now: now.addingTimeInterval(1))
        #expect(retry.factsFiled == 1 && retry.refusedSources == 0)
        #expect(await latch.calls == callsBeforeRetry + 1, "the retry re-runs inference on the refused source")
        let fact = try #require(try await estate.kgFacts(sourceDrawerIDEq: middleID).first)
        #expect(fact.trust == .derived)
        #expect(try await estate.countFactExtractionDebt() == 0)
        #expect(try await checkpoint(kit, handle, sourceID: middleID)?.sourceChangeRefusals == nil,
            "a successful publication clears the refusal count")
    }

    /// Test seam: sets the partial-pass count in a source's fact checkpoint,
    /// so a test can see whether a reset carries the bound over.
    private func seedPartialPasses(_ kit: GeniusLocusKit, _ handle: EstateHandle, sourceID: String, _ passes: Int) async throws {
        try await seedCheckpoint(kit, handle, sourceID: sourceID) { $0.partialPasses = passes }
    }

    @Test("a source re-graded under every inference re-infers once on the next run, then backs off")
    func repeatedRefusalBacksOff() async throws {
        let (kit, handle) = try await openEstate(owner: "refusal-backoff")
        let text = "Jack's birthday is June 20th."
        let drawer = try await capture(kit, handle, content: text)
        let calls = Tally()
        let model = spec()
        let extractor = ClosureFactExtractor(spec: model) { request in
            // Every model call re-grades the source (trust alternates).
            let call = await calls.record()
            try await kit.mutate(handle, MutateFrame(rowID: drawer.id, kind: .correctTrust(call % 2 == 1 ? .derived : .observed)), now: now)
            return FactExtractionResponse(sourceDigest: request.sourceDigest,
                providerID: model.providerID, modelID: model.modelID,
                modelVersion: model.modelVersion, schemaVersion: model.schemaVersion,
                candidates: [FactCandidate(subject: "Jack", predicate: "birthday", object: "June 20th",
                    evidenceQuote: text, confidence: 0.97, searchAliases: [])])
        }
        _ = try await kit.activateFactExtractor(extractor, recipeID: "refusal-backoff", for: handle)
        #expect(try await kit.runFactExtractionBatch(handle, now: now).refusedSources == 1)
        let first = try #require(try await checkpoint(kit, handle, sourceID: drawer.id))
        #expect(first.sourceChangeRefusals == 1 && first.nextAttemptAt == 0, "the first refusal re-infers on the next run")
        try await seedPartialPasses(kit, handle, sourceID: drawer.id, 1)
        #expect(try await kit.runFactExtractionBatch(handle, now: now.addingTimeInterval(1)).refusedSources == 1)
        let second = try #require(try await checkpoint(kit, handle, sourceID: drawer.id))
        #expect(second.sourceChangeRefusals == 2 && second.nextAttemptAt > now.addingTimeInterval(1).timeIntervalSince1970)
        #expect(second.partialPasses == 1, "a refusal carries the partial-pass bound over")
        let before = await calls.count
        let waiting = try await kit.runFactExtractionBatch(handle, now: now.addingTimeInterval(2))
        #expect(waiting.refusedSources == 0 && waiting.factsFiled == 0)
        #expect(await calls.count == before, "a backed-off source is not re-inferred")
    }

    @Test("inference spanning runs restarts at byte zero when the source's access changes between runs")
    func accessChangeBetweenRunsRestartsInference() async throws {
        let (kit, handle) = try await openEstate(owner: "access-between-runs")
        let factText = "Jack's birthday is June 20th."
        // The fact sits in the first of two model windows, so it is inferred
        // one run before the source is published.
        let source = factText + " " + String(repeating: "é😀 Background material. ", count: 40)
        let drawer = try await capture(kit, handle, content: source)
        let model = FactExtractorModelSpec(providerID: "test-provider", modelID: "nuextract-test",
            modelVersion: "q8", schemaVersion: "kgfact-extraction-v1",
            extractorKind: .specializedModel, maximumInputCharacters: 700, maximumFactsPerSource: 8)
        let factCalls = Tally()
        let extractor = ClosureFactExtractor(spec: model) { request in
            let found = request.sourceText.contains(factText)
            if found { await factCalls.record() }
            return FactExtractionResponse(sourceDigest: request.sourceDigest,
                providerID: model.providerID, modelID: model.modelID,
                modelVersion: model.modelVersion, schemaVersion: model.schemaVersion,
                candidates: found ? [FactCandidate(subject: "Jack", predicate: "birthday", object: "June 20th",
                    evidenceQuote: factText, confidence: 0.97)] : [])
        }
        _ = try await kit.activateFactExtractor(extractor, recipeID: "access-between-runs", for: handle)
        let first = try await kit.runFactExtractionBatch(handle, now: now)
        #expect(first.chunksProcessed == 1 && first.factsFiled == 0)
        #expect(await factCalls.count == 1)
        try await seedCheckpoint(kit, handle, sourceID: drawer.id) { $0.partialPasses = 1; $0.coordinationFirstOwedAt = 1234 }
        try await kit.mutate(handle, MutateFrame(rowID: drawer.id, kind: .correctSensitivity(.elevated)), now: now)
        let second = try await kit.runFactExtractionBatch(handle, now: now.addingTimeInterval(1))
        #expect(second.factsFiled == 0, "no fact inferred under the old policy is published under the new one")
        #expect(await factCalls.count == 2, "inference restarted at byte zero under the new policy")
        let restarted = try #require(try await checkpoint(kit, handle, sourceID: drawer.id))
        #expect(restarted.partialPasses == 1, "the restart carries the partial-pass bound over")
        #expect(restarted.coordinationFirstOwedAt == 1234, "the restart keeps the source's first-owed time")
        _ = try await kit.payDutyUntilSettled(.factExtraction, in: handle, now: now.addingTimeInterval(2))
        let fact = try #require(try await kit.estate(for: handle).allKGFacts().first { $0.sourceDrawerID == drawer.id })
        #expect(fact.adjectiveSensitivity == .elevated)
    }
}
