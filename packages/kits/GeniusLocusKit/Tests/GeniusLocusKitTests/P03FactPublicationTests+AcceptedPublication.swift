// P03FactPublicationTests+AcceptedPublication.swift
// P03FactPublicationTests: accepted results publish with their facts and replace machine facts (suite declared in P03FactPublicationTests.swift).

import CorpusKit
import FactExtractionKit
import FactExtractionKitProviders
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import Testing
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
@_spi(Testing) @testable import GeniusLocusKit
import SubstrateTypes

extension P03FactPublicationTests {
    @Test("accepted result and canonical facts become visible together and replay is idempotent")
    func acceptedResultAndFactsPublishTogether() async throws {
        let (kit, handle, _) = try await openEstate("p03-accepted-publication")
        let sourceText = "Jack's birthday is June 20th."
        let source = try await capture(kit, handle, sourceText)
        let model = spec()
        let extractor = ClosureFactExtractor(spec: model) { request in
            FactExtractionResponse(sourceDigest: request.sourceDigest,
                providerID: model.providerID, modelID: model.modelID,
                modelVersion: model.modelVersion, schemaVersion: model.schemaVersion,
                candidates: [FactCandidate(subject: "Jack", predicate: "birthday", object: "June 20th",
                    evidenceQuote: sourceText, confidence: 0.97)])
        }
        _ = try await kit.activateFactExtractor(extractor, recipeID: "p03-accepted-recipe", for: handle)

        let report = try await kit.runFactExtractionBatch(handle, now: now)
        #expect(report.completedSources == 1 && report.factsFiled == 1)
        let accepted = try #require(try await kit.acceptedFactDerivation(handle, sourceID: source.id))
        #expect(accepted.outcome == .completeWithResults)
        let estate = try await kit.estate(for: handle)
        let visible = try await estate.allKGFacts()
        #expect(visible.contains { $0.sourceDrawerID == source.id && $0.subject == "Jack" && $0.predicate == "birthday" })

        let replay = try await kit.runFactExtractionBatch(handle, now: now.addingTimeInterval(1))
        #expect(replay.factsFiled == 0)
        #expect(try await kit.acceptedFactDerivation(handle, sourceID: source.id)?.resultID == accepted.resultID)
        #expect(try await estate.allKGFacts().filter { $0.sourceDrawerID == source.id }.count == 1)
    }

    @Test("a recipe refresh's equal-rank result is selected because its recipe is active, and replaces the old machine facts")
    func completeEmptyReplacementPreservesManualFacts() async throws {
        let (kit, handle, storage) = try await openEstate("p03-empty-publication")
        let sourceText = "Jack's birthday is June 20th."
        let source = try await capture(kit, handle, sourceText)
        let firstModel = spec("p03-first")
        let first = ClosureFactExtractor(spec: firstModel) { request in
            FactExtractionResponse(sourceDigest: request.sourceDigest,
                providerID: firstModel.providerID, modelID: firstModel.modelID,
                modelVersion: firstModel.modelVersion, schemaVersion: firstModel.schemaVersion,
                candidates: [FactCandidate(subject: "Jack", predicate: "birthday", object: "June 20th",
                    evidenceQuote: sourceText, confidence: 0.97)])
        }
        _ = try await kit.activateFactExtractor(first, recipeID: "p03-first-recipe", for: handle)
        _ = try await kit.runFactExtractionBatch(handle, now: now)
        let previouslyAccepted = try #require(try await kit.acceptedFactDerivation(handle, sourceID: source.id))
        let estate = try await kit.estate(for: handle)
        let previouslyVisibleMachineFactIDs = Set(try await estate.allKGFacts()
            .filter { $0.sourceDrawerID == source.id }.map(\.id))
        let manual = try await kit.captureKGFact(handle, id: "p03-manual-birthday", subject: "Jack",
            predicate: "birthday-note", object: "confirmed by a person", sourceDrawerID: source.id,
            addedBy: "human", now: now)
        let otherSource = try await capture(kit, handle, "Riley works in Toronto.")
        let unrelated = try await kit.captureKGFact(handle, id: "p03-unrelated-manual-fact", subject: "Riley",
            predicate: "work-note", object: "recorded separately", sourceDrawerID: otherSource.id,
            addedBy: "human", now: now)

        let emptyModel = spec("p03-empty")
        let empty = ClosureFactExtractor(spec: emptyModel) { request in
            FactExtractionResponse(sourceDigest: request.sourceDigest,
                providerID: emptyModel.providerID, modelID: emptyModel.modelID,
                modelVersion: emptyModel.modelVersion, schemaVersion: emptyModel.schemaVersion,
                candidates: [])
        }
        _ = try await kit.activateFactExtractor(empty, recipeID: "p03-empty-recipe", for: handle)
        let report = try await kit.runFactExtractionBatch(handle, now: now.addingTimeInterval(1))
        #expect(report.completedSources == 2 && report.factsFiled == 0)

        let selected = try #require(try await kit.acceptedFactDerivation(handle, sourceID: source.id))
        let storedResults = try await storage.rowStore.query(table: "derivation_results",
            where: .and([
                .eq(Column(table: "derivation_results", name: "source_id"), .text(source.id)),
                .eq(Column(table: "derivation_results", name: "task_id"), .text(FactDerivationAdapter.taskID)),
            ]), orderBy: [], limit: nil, offset: nil)
        let emptyCandidates = storedResults.compactMap { row -> DerivationResult? in
            guard case let .blob(envelope)? = row["envelope"],
                  let decoded = try? JSONDecoder().decode(DerivationResult.self, from: envelope),
                  decoded.outcome == .completeEmpty else { return nil }
            return decoded
        }
        // Both results rank 1; the empty one is the active recipe's, so it is
        // selected whichever result identity is lower.
        #expect(selected.resultID != previouslyAccepted.resultID)
        #expect(emptyCandidates.map(\.resultID) == [selected.resultID])
        #expect(selected.providerRecipeID == emptyCandidates.first?.providerRecipeID)
        #expect(try await DerivationStore(storage: storage).result(id: previouslyAccepted.resultID) == previouslyAccepted,
            "superseded result envelopes remain immutable history")
        let visible = try await estate.allKGFacts()
        #expect(!previouslyVisibleMachineFactIDs.isEmpty)
        #expect(Set(visible.map(\.id)) == Set([manual.id, unrelated.id]),
            "the old recipe's machine facts are no longer served; manual facts stay")
    }

    @Test("higher-ranked complete-empty publication replaces machine facts and a retained lower-ranked refresh settles debt")
    func higherRankedEmptyReplacementAndRetainedRefreshSettleDebt() async throws {
        let (kit, handle, storage) = try await openEstate("p03-ranked-empty-publication")
        let sourceText = "Casey keeps a blue notebook."
        let source = try await capture(kit, handle, sourceText)
        let initialModel = spec("p03-ranked-initial")
        let initialExtractor = ClosureFactExtractor(spec: initialModel) { request in
            FactExtractionResponse(sourceDigest: request.sourceDigest,
                providerID: initialModel.providerID, modelID: initialModel.modelID,
                modelVersion: initialModel.modelVersion, schemaVersion: initialModel.schemaVersion,
                candidates: [FactCandidate(subject: "Casey", predicate: "keeps", object: "blue notebook",
                    evidenceQuote: sourceText, confidence: 0.96)])
        }
        let originalRecipe = "p03-ranked-initial-recipe"
        _ = try await kit.activateFactExtractor(initialExtractor, recipeID: originalRecipe, for: handle)
        #expect(try await kit.runFactExtractionBatch(handle, now: now).factsFiled == 1)
        let oldAccepted = try #require(try await kit.acceptedFactDerivation(handle, sourceID: source.id))
        let estate = try await kit.estate(for: handle)
        let oldMachineIDs = Set(try await estate.allKGFacts().filter { $0.sourceDrawerID == source.id }.map(\.id))
        #expect(!oldMachineIDs.isEmpty)

        let manual = try await kit.captureKGFact(handle, id: "p03-ranked-manual", subject: "Casey",
            predicate: "notebook-note", object: "confirmed by a person", sourceDrawerID: source.id,
            addedBy: "human", now: now)
        let otherSource = try await capture(kit, handle, "Jordan studies astronomy.")
        let unrelated = try await kit.captureKGFact(handle, id: "p03-ranked-unrelated", subject: "Jordan",
            predicate: "study-note", object: "recorded separately", sourceDrawerID: otherSource.id,
            addedBy: "human", now: now)

        let highProfile = "p03-explicitly-higher-qualified"
        let highEmpty = try DerivationResult(workKey: oldAccepted.workKey, producerDeviceID: "local-test",
            packageID: "p03-ranked-empty@1", providerRecipeID: "p03-ranked-empty-recipe",
            qualityProfileID: highProfile, outcome: .completeEmpty,
            coverage: DerivationCoverage(requestedShapeIDs: [FactDerivationAdapter.shapeID],
                coveredRangesByShape: [FactDerivationAdapter.shapeID: [
                    .init(start: 0, end: sourceText.utf8.count)
                ]], complete: true), artifactRefs: [], createdAt: EpochMillis.from(now) + 1)
        let derivations = DerivationStore(storage: storage)
        try await derivations.stage(highEmpty)
        let currentSnapshot = DerivationSourceSnapshot(revision: oldAccepted.workKey.sourceRevision, text: sourceText)
        let policy = DerivationAcceptancePolicy(taskID: oldAccepted.workKey.taskID,
            semanticRecipeID: oldAccepted.workKey.semanticRecipeID, catalogID: oldAccepted.workKey.catalogID,
            targetPolicyRevision: oldAccepted.workKey.targetPolicyRevision,
            qualityRanks: [oldAccepted.qualityProfileID: 1, highProfile: 2])
        let prepared = try #require(try await derivations.prepare(resultID: highEmpty.resultID,
            source: currentSnapshot, policy: policy).prepared)
        let context = FactDerivationPublicationContext(resultID: highEmpty.resultID,
            workKeyDigest: try oldAccepted.workKey.digest(),
            sourceRevisionDigest: try oldAccepted.workKey.sourceRevision.digest(),
            expectedContentKind: source.contentKind.rawValue)
        let store = try await DrawerStore(storage: storage, now: now)
        let published = try await store.publishExtractedFacts(sourceID: source.id, expectedContent: sourceText,
            recipeID: oldAccepted.providerRecipeID, facts: [], now: now.addingTimeInterval(1), derivation: context,
            acceptDerivation: { rows, guardedSource in
                let snapshot = DerivationSourceSnapshot(revision: SourceRevision(
                    estateID: handle.estateUUID.uuidString.lowercased(), sourceID: guardedSource.sourceID,
                    contentDigest: DerivationIdentity.contentDigest(guardedSource.content),
                    contextRevision: "content-kind:\(guardedSource.contentKind)"),
                    text: guardedSource.content)
                switch try await DerivationStore.commit(prepared, currentSource: snapshot, rowStore: rows) {
                case .accepted: return FactDerivationPublicationDecision.publish
                case .retained: return FactDerivationPublicationDecision.retainExisting
                default: return FactDerivationPublicationDecision.refuse
                }
            })
        #expect(published == 0)
        #expect(try await kit.acceptedFactDerivation(handle, sourceID: source.id)?.resultID == highEmpty.resultID)
        #expect(try await derivations.result(id: oldAccepted.resultID) == oldAccepted)
        #expect(Set(try await estate.allKGFacts().map(\.id)) == Set([manual.id, unrelated.id]))
        for factID in oldMachineIDs {
            let stored = try await storage.rowStore.query(table: "kg_facts",
                where: .eq(Column(table: "kg_facts", name: "id"), .text(factID)),
                orderBy: [], limit: 1, offset: nil)
            #expect(!stored.isEmpty, "the replaced extraction row remains in raw history")
        }

        let lowerModel = spec("p03-ranked-lower-refresh")
        let lowerExtractor = ClosureFactExtractor(spec: lowerModel) { request in
            let candidates = request.sourceText == sourceText
                ? [FactCandidate(subject: "Casey", predicate: "keeps", object: "blue notebook",
                    evidenceQuote: sourceText, confidence: 0.91)] : []
            return FactExtractionResponse(sourceDigest: request.sourceDigest,
                providerID: lowerModel.providerID, modelID: lowerModel.modelID,
                modelVersion: lowerModel.modelVersion, schemaVersion: lowerModel.schemaVersion, candidates: candidates)
        }
        _ = try await kit.activateFactExtractor(lowerExtractor, recipeID: "p03-ranked-lower-recipe", for: handle)
        let refreshed = try await kit.runFactExtractionBatch(handle, now: now.addingTimeInterval(2))
        #expect(refreshed.completedSources == 2 && refreshed.factsFiled == 0,
            "retained recipe refresh report completed=\(refreshed.completedSources), filed=\(refreshed.factsFiled), scanned=\(refreshed.scannedSources), skipped=\(refreshed.skippedSources), failed=\(refreshed.failedSources), chunks=\(refreshed.chunksProcessed)")
        #expect(try await kit.acceptedFactDerivation(handle, sourceID: source.id)?.resultID == highEmpty.resultID)
        #expect(Set(try await estate.allKGFacts().map(\.id)) == Set([manual.id, unrelated.id]))
        let retry = try await kit.runFactExtractionBatch(handle, now: now.addingTimeInterval(3))
        #expect(retry.completedSources == 0 && retry.factsFiled == 0)
    }
}
