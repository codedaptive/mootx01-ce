// FactExtractionDutyTests+Publication.swift
// FactExtractionDutyTests: failure codes, grounded filing, empty and rejected outcomes, recipe refresh (suite declared in FactExtractionDutyTests.swift).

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
    @Test func familyFailureCheckpointCountsUseFiniteCodes() throws {
        for (wire, code) in [
            ("unavailable", "groupFailureUnavailable"),
            ("invalidRequest", "groupFailureInvalidRequest"),
            ("inferenceFailed", "groupFailureInferenceFailed"),
            ("malformedResponse", "groupFailureMalformedResponse"),
            ("needsSubdivision", "groupFailureNeedsSubdivision"),
            ("timedOut", "groupFailureTimedOut")
        ] {
            #expect(FactRejectionDiagnostics.code("group_failure:generation:assistant_info:\(wire)") == code)
            #expect(FactRejectionDiagnostics.code("group_failure:other:\(wire)") == code)
        }
        #expect(FactRejectionDiagnostics.code("group_failure:parse:other:unknown model text") == "other")
        #expect(FactRejectionDiagnostics.code("group_failure:parse:other:timedOut:source text") == "other")
        let counts = [FactRejectionDiagnostics.code("group_failure:parse:work:malformedResponse"): 2]
        let data = try JSONEncoder().encode(counts)
        #expect(try JSONDecoder().decode([String: Int].self, from: data) == ["groupFailureMalformedResponse": 2])
    }

    @Test("files a grounded KGFact with provenance and settles debt")
    func filesGroundedFact() async throws {
        let (kit, handle) = try await openEstate(owner: "fact-grounded")
        let source = "Jack's birthday is June 20th."
        let drawer = try await capture(kit, handle, content: source)
        let model = spec()
        let extractor = ClosureFactExtractor(spec: model) { request in
            #expect(request.sourceText.contains("Jack"))
            #expect(!request.eligibleSourceSpans.isEmpty)
            return FactExtractionResponse(
                sourceDigest: request.sourceDigest,
                providerID: model.providerID, modelID: model.modelID,
                modelVersion: model.modelVersion, schemaVersion: model.schemaVersion,
                candidates: [FactCandidate(
                    subject: "Jack", predicate: "birthday", object: "June 20th",
                    evidenceQuote: source, confidence: 0.97,
                    searchAliases: ["Jack birthday", "when is Jack's birthday"])])
        }
        _ = try await kit.activateFactExtractor(
            extractor, recipeID: "nuextract-b1-q8-v1", for: handle)
        let report = try await kit.runFactExtractionBatch(handle, now: now)
        #expect(report.completedSources == 1 && report.factsFiled == 1)
        #expect(report.candidatesRejected == 0 && report.failedSources == 0)

        let estate = try await kit.estate(for: handle)
        let fact = try #require(try await estate.allKGFacts().first)
        #expect(UUID(uuidString: fact.id) != nil)
        #expect(fact.sourceDrawerID == drawer.id)
        #expect(fact.evidenceQuote == source)
        #expect(fact.evidenceStart == 0 && fact.evidenceEnd == source.unicodeScalars.count)
        #expect(fact.sourceDigest.count == 64)
        #expect(fact.extractorModelID == model.modelID)
        #expect(fact.searchProjection.contains("when is Jack's birthday"))
        #expect(fact.searchProjectionVersion == FactSearchProjection.version)
        #expect(fact.extractorClass == .specializedModel)
        #expect(fact.confidenceBand == .certain)
        #expect(fact.isProvisional, "every extracted fact is stored provisional (contract 2.0.0 C17)")
        #expect(try await estate.getDrawers(ids: [drawer.id]).first?.areFactsExtracted == true)

        let replay = try await kit.runFactExtractionBatch(handle, now: now)
        #expect(replay.completedSources == 0 && replay.factsFiled == 0)
    }

    @Test("valid empty settles; unusable output retries once then remains rejected")
    func zeroAndUngroundedOutcomes() async throws {
        let (zeroKit, zeroHandle) = try await openEstate(owner: "fact-zero")
        let zeroDrawer = try await capture(zeroKit, zeroHandle, content: "A friendly hello.")
        let model = spec(.foundationModel)
        let empty = ClosureFactExtractor(spec: model) { request in
            FactExtractionResponse(
                sourceDigest: request.sourceDigest,
                providerID: model.providerID, modelID: model.modelID,
                modelVersion: model.modelVersion, schemaVersion: model.schemaVersion,
                candidates: [])
        }
        _ = try await zeroKit.activateFactExtractor(
            empty, recipeID: "apple-system-v1", for: zeroHandle)
        let zero = try await zeroKit.runFactExtractionBatch(zeroHandle, now: now)
        #expect(zero.completedSources == 1 && zero.factsFiled == 0)
        let zeroEstate = try await zeroKit.estate(for: zeroHandle)
        #expect(try await zeroEstate.getDrawers(ids: [zeroDrawer.id]).first?.areFactsExtracted == true)
        #expect(try await zeroEstate.allKGFacts().isEmpty)

        let (badKit, badHandle) = try await openEstate(owner: "fact-bad")
        let badDrawer = try await capture(
            badKit, badHandle, content: "Jack's birthday is June 20th.")
        let bad = ClosureFactExtractor(spec: model) { request in
            FactExtractionResponse(
                sourceDigest: request.sourceDigest,
                providerID: model.providerID, modelID: model.modelID,
                modelVersion: model.modelVersion, schemaVersion: model.schemaVersion,
                candidates: [FactCandidate(
                    subject: "Jack", predicate: "birthday", object: "July 4th",
                    evidenceQuote: "Jack's birthday is July 4th.", confidence: 0.99)])
        }
        _ = try await badKit.activateFactExtractor(
            bad, recipeID: "apple-system-v1", for: badHandle)
        let rejected = try await badKit.runFactExtractionBatch(badHandle, now: now)
        #expect(rejected.completedSources == 0 && rejected.failedSources == 1
                    && rejected.factsFiled == 0 && rejected.candidatesRejected == 1)
        let badEstate = try await badKit.estate(for: badHandle)
        #expect(try await badEstate.getDrawers(ids: [badDrawer.id]).first?.areFactsExtracted == false)
        #expect(try await badKit.factExtractionWorkStatus(badHandle, now: now).retrying == 1)
        #expect(try await badKit.runFactExtractionBatch(badHandle, now: now).failedSources == 0)
        let later = now.addingTimeInterval(31)
        #expect(try await badKit.runFactExtractionBatch(badHandle, now: later).rejectedSources == 1)
        #expect(try await badKit.factExtractionWorkStatus(badHandle, now: later).rejected == 1)
        #expect(try await badKit.payDutyUntilSettled(.factExtraction, in: badHandle, now: later).unitsPaid == 0)
        #expect(try await badEstate.allKGFacts().isEmpty)
    }

    @Test("recipe refresh follows accepted results and preserves manual facts")
    func recipeReplacementPreservesManualFacts() async throws {
        let (kit, handle) = try await openEstate(owner: "fact-recipe-replacement")
        let source = "Jack's birthday is June 20th."
        let drawer = try await capture(kit, handle, content: source)
        let firstModel = spec()
        let first = ClosureFactExtractor(spec: firstModel) { request in
            FactExtractionResponse(
                sourceDigest: request.sourceDigest,
                providerID: firstModel.providerID, modelID: firstModel.modelID,
                modelVersion: firstModel.modelVersion,
                schemaVersion: firstModel.schemaVersion,
                candidates: [FactCandidate(
                    subject: "Jack", predicate: "birthday", object: "June 20th",
                    evidenceQuote: source, confidence: 0.97)])
        }
        _ = try await kit.activateFactExtractor(
            first, recipeID: "nuextract-b1-q8-v1", for: handle)
        _ = try await kit.runFactExtractionBatch(handle, now: now)
        let estate = try await kit.estate(for: handle)
        let oldMachineID = try #require(try await estate.allKGFacts().first).id
        let oldAccepted = try #require(try await kit.acceptedFactDerivation(handle, sourceID: drawer.id))

        let manual = try await kit.captureKGFact(
            handle, id: "manual-jack-birthday-note", subject: "Jack",
            predicate: "birthday-note", object: "confirmed by Bob",
            sourceDrawerID: drawer.id, addedBy: "human", now: now)

        let replacementModel = FactExtractorModelSpec(
            providerID: "test-provider", modelID: "nuextract-replacement",
            modelVersion: "q8", schemaVersion: "kgfact-extraction-v2",
            extractorKind: .specializedModel, maximumInputCharacters: 16_384,
            maximumFactsPerSource: 8)
        let replacement = ClosureFactExtractor(spec: replacementModel) { request in
            FactExtractionResponse(
                sourceDigest: request.sourceDigest,
                providerID: replacementModel.providerID,
                modelID: replacementModel.modelID,
                modelVersion: replacementModel.modelVersion,
                schemaVersion: replacementModel.schemaVersion,
                candidates: [FactCandidate(
                    subject: "Jack", predicate: "birthday", object: "June 20th",
                    evidenceQuote: source, confidence: 0.97)])
        }
        #expect(try await kit.activateFactExtractor(
            replacement, recipeID: "nuextract-replacement-v2", for: handle) == 1)
        let report = try await kit.runFactExtractionBatch(handle, now: now)
        let selected = try #require(try await kit.acceptedFactDerivation(handle, sourceID: drawer.id))
        // The active recipe's result is selected, and its identical claim
        // refreshes the stored row in place: nothing new is filed, the id is
        // kept and the row carries the replacement's metadata.
        #expect(selected.resultID != oldAccepted.resultID)
        #expect(report.completedSources == 1 && report.factsFiled == 0)
        let active = try await estate.allKGFacts()
        #expect(active.count == 2 && active.contains { $0.id == manual.id })
        #expect(active.contains { $0.id == oldMachineID && $0.extractorModelID == replacementModel.modelID })

        // A complete-empty result competes under the same acceptance policy.
        // Recipe activation alone neither wins acceptance nor retracts manual facts.
        let empty = ClosureFactExtractor(spec: replacementModel) { request in
            FactExtractionResponse(sourceDigest: request.sourceDigest,
                providerID: replacementModel.providerID, modelID: replacementModel.modelID,
                modelVersion: replacementModel.modelVersion, schemaVersion: replacementModel.schemaVersion,
                candidates: [])
        }
        _ = try await kit.activateFactExtractor(empty, recipeID: "empty-generation", for: handle)
        #expect(try await kit.runFactExtractionBatch(handle, now: now).completedSources == 1)
        let afterEmpty = try #require(try await kit.acceptedFactDerivation(handle, sourceID: drawer.id))
        let finalFacts = try await estate.allKGFacts()
        #expect(finalFacts.contains { $0.id == manual.id })
        #expect(finalFacts.count == (afterEmpty.outcome == .completeEmpty ? 1 : 2))
    }
}
