// FactExtractionDutyTests+Templates.swift
// FactExtractionDutyTests: template libraries, template bits and recipe identity (suite declared in FactExtractionDutyTests.swift).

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
    /// An extractor that fills a template library and extracts nothing.
    private struct TemplatedExtractor: FactExtractor {
        let spec: FactExtractorModelSpec
        let templateLibrary: FactTemplateLibrary?
        func extract(_ request: FactExtractionRequest) async throws -> FactExtractionResponse {
            FactExtractionResponse(sourceDigest: request.sourceDigest, providerID: spec.providerID,
                modelID: spec.modelID, modelVersion: spec.modelVersion, schemaVersion: spec.schemaVersion, candidates: [])
        }
    }

    @Test("activation checks a template library against the recorded bits and records it")
    func templateBitsAreCheckedAndRecordedAtActivation() async throws {
        let (kit, handle) = try await openEstate(owner: "template-bits")
        let registry = FactExtractorModelStore(storage: try await kit.migrationStorage(for: handle))
        let first = TemplatedExtractor(spec: spec(), templateLibrary: try library(["age": 0, "birthday": 2], digest: "lib-a"))
        _ = try await kit.activateFactExtractor(first, recipeID: "templated-a", for: handle)
        #expect(try await registry.recordedTemplateBits() == ["age": 0, "birthday": 2])
        let active = try await registry.active()
        // A library that moves a recorded template is refused before any write.
        let moved = TemplatedExtractor(spec: spec(), templateLibrary: try library(["age": 0, "birthday": 5], digest: "lib-b"))
        await #expect(throws: GeniusLocusKitError.templateLibraryRefused(
            .reassignedBit(template: "birthday", recordedBit: 2, libraryBit: 5))) {
            _ = try await kit.activateFactExtractor(moved, recipeID: "templated-b", for: handle)
        }
        #expect(try await registry.active() == active)
        #expect(try await registry.all().count == 1)
        // A library that keeps every recorded bit and adds one on a free bit activates and extends the record.
        let grown = TemplatedExtractor(spec: spec(),
            templateLibrary: try library(["age": 0, "birthday": 2, "health": 29], digest: "lib-c"))
        _ = try await kit.activateFactExtractor(grown, recipeID: "templated-c", for: handle)
        #expect(try await registry.recordedTemplateBits() == ["age": 0, "birthday": 2, "health": 29])
        // An extractor without a template library records nothing and is never refused.
        _ = try await kit.activateFactExtractor(TemplatedExtractor(spec: spec(), templateLibrary: nil),
            recipeID: "plain", for: handle)
        #expect(try await registry.recordedTemplateBits() == ["age": 0, "birthday": 2, "health": 29])
    }

    @Test("a retired template's bit stays reserved when the same recipe is re-activated")
    func retiredTemplateBitStaysReservedAcrossReactivation() async throws {
        let (kit, handle) = try await openEstate(owner: "retired-bit")
        for (bits, digest) in [(["x": 5], "lib-1"), (["z": 6], "lib-2")] {
            _ = try await kit.activateFactExtractor(TemplatedExtractor(spec: spec(),
                templateLibrary: try library(bits, digest: digest)), recipeID: "same-recipe", for: handle)
        }
        await #expect(throws: GeniusLocusKitError.templateLibraryRefused(
            .bitHeldByAnotherTemplate(bit: 5, recordedTemplate: "x", libraryTemplate: "y"))) {
            _ = try await kit.activateFactExtractor(TemplatedExtractor(spec: spec(),
                templateLibrary: try library(["y": 5], digest: "lib-3")), recipeID: "same-recipe", for: handle)
        }
    }

    /// A typed checkpoint staged under one template library, then continued by
    /// an extractor on another (a re-exported selector package), restarts at
    /// byte zero under the active library instead of failing the storage guard
    /// at publish on every pass (CONTRACT C15). Rust twin:
    /// `rust/tests/template_checkpoint_relibrary_tests.rs`.
    @Test("a checkpoint staged under another template library restarts under the active one")
    func checkpointStagedUnderAnotherLibraryRestarts() async throws {
        let (kit, handle) = try await openEstate(owner: "template-relibrary")
        let factText = "Jane is an engineer at Acme."
        let drawer = try await capture(kit, handle, content: factText + String(repeating: " Trailing filler content.", count: 40))
        let firstCalls = RelibraryCalls(), secondCalls = RelibraryCalls()
        _ = try await kit.activateFactExtractor(try relibraryExtractor("lib-a", firstCalls), recipeID: "relibrary", for: handle)
        let first = try await kit.runFactExtractionBatch(handle, now: now)
        #expect(first.factsFiled == 0 && first.chunksProcessed == 1 && first.failedSources == 0,
            "precondition: the first chunk is extracted without a failure and staged, not published")
        #expect(firstCalls.value == 1, "precondition: lib-a answered with the fact from the first chunk")
        let checkpoints = try await kit.factCheckpoints(handle)
        let staged = try JSONDecoder().decode(FactExtractionProgress.self, from: try #require(
            try await checkpoints.read(id: GeniusLocusKit.factWorkID(drawer.id), stream: GeniusLocusKit.factWorkStream)))
        #expect(staged.typed?.candidates.map { $0.canonicalValue.templatePayload?.libraryDigest } == ["lib-a"],
            "precondition: the checkpoint holds a candidate projected under lib-a")

        _ = try await kit.activateFactExtractor(try relibraryExtractor("lib-b", secondCalls), recipeID: "relibrary", for: handle)
        var filed = 0
        for index in 1..<16 where filed == 0 {
            filed += try await kit.runFactExtractionBatch(handle, now: now.addingTimeInterval(Double(index))).factsFiled
        }
        #expect(filed == 1)
        // The fact sits in the first chunk, so lib-b saw it only because the
        // checkpoint restarted at byte zero.
        #expect(firstCalls.value == 1 && secondCalls.value == 1)
        let page = try await kit.queryFacts(FactQuery(catalogID: FactShapeCatalog.catalogID, predicateIDs: ["works_at"],
            scope: .sourceIDs([drawer.id]), modalities: [.factual, .quoted], limit: 10), in: handle)
        #expect(page.facts.map { $0.canonicalValue.templatePayload?.libraryDigest } == ["lib-b"])
        #expect(page.facts.map(\.fact.object) == ["Acme"])
    }

    @Test("a template extraction stores the template bit and the fact query filters on it")
    func templateExtractionStoresTheTemplateBit() async throws {
        let (kit, handle) = try await openEstate(owner: "template-e2e")
        let drawer = try await capture(kit, handle, content: "Jane is an engineer at Acme.")
        let library = try FactTemplateLibrary(definitions: [JSONDecoder().decode(FactTemplateDefinition.self,
            from: JSONSerialization.data(withJSONObject: [
                "schema_version": 2, "template": "occupation", "parent": "Routine Activities", "shape": "factoid", "bit": 9,
                "fields": ["subject", "value", "qualifier"],
                "field_types": ["subject": "string", "value": "string", "qualifier": "string"],
                "required_fields": ["subject", "value"],
                "variants": [String: Any](), "fixed": [String: Any](), "extras": [String](),
                "slot_map": ["subject": ["subject"], "value": ["role", "employer"], "qualifier": ["employer"]],
                "projection": ["subject": ["subject"], "predicates": [["predicate": "works_at", "object": "qualifier"],
                                                                     ["predicate": "has_role", "object": "value"]]]] as [String: Any]))], digest: "e2e-library")
        let model = spec()
        let wide = FactExtractorModelSpec(providerID: model.providerID, modelID: model.modelID,
            modelVersion: model.modelVersion, schemaVersion: model.schemaVersion, extractorKind: model.extractorKind,
            maximumInputCharacters: 1_000_000, maximumFactsPerSource: model.maximumFactsPerSource)
        let extractor = SelectedTinyFactExtractor(spec: wide, library: library,
            selector: AllTemplates(templates: ["occupation"])) { _, _ in
            #"{"occupation":[{"subject":"Jane","value":"engineer","qualifier":"Acme"}]}"#
        }
        _ = try await kit.activateFactExtractor(extractor, recipeID: "template-e2e", for: handle)
        var filed = 0
        for index in 0..<16 where filed == 0 {
            filed += try await kit.runFactExtractionBatch(handle, now: now.addingTimeInterval(Double(index))).factsFiled
        }
        let fact = try #require(try await kit.recallKGFacts(handle).first {
            $0.sourceDrawerID == drawer.id && $0.predicate == "works_at" })
        #expect(fact.templateBitmap == 1 << 9)
        #expect(fact.templateBits == [9])
        func query(_ mask: Int64) -> FactQuery {
            FactQuery(catalogID: FactShapeCatalog.catalogID, predicateIDs: ["works_at"],
                scope: .sourceIDs([drawer.id]), modalities: [.factual, .quoted], limit: 10, templateMask: mask)
        }
        let page = try await kit.queryFacts(query(1 << 9), in: handle)
        #expect(page.facts.map(\.fact.id) == [fact.id])
        #expect(try await kit.queryFacts(query(1 << 2), in: handle).facts.isEmpty)
    }

    /// The typed publisher checks its own receipts, as Rust's `publish_typed_attempt` does: a result whose
    /// exclusion reason cites a qualification receipt this device has not
    /// accepted is refused, so nothing is published and no pointer names it.
    /// The same coverage without the citation publishes. Rust twin:
    /// `sqlite_typed_publication_refuses_an_unaccepted_cited_receipt`.
    @Test("the typed publisher refuses a result citing a receipt it has not accepted")
    func typedPublisherRefusesAnUnacceptedCitedReceipt() async throws {
        let (kit, handle) = try await openEstate(owner: "publisher-own-receipts")
        let text = "Ada's birthday is June 20."
        let drawer = try await capture(kit, handle, content: text)
        _ = try await kit.activateFactExtractor(TemplatedExtractor(spec: spec(), templateLibrary: nil),
                                                recipeID: "own-receipts", for: handle)
        let storage = try #require(await kit.storages[handle])
        let recipeID = try #require(try await FactExtractorModelStore(storage: storage).active()?.recipeID)
        let store = try await kit.ensureKGStore(for: handle, now: now)
        let derivations = DerivationStore(storage: storage)
        let estateID = handle.estateUUID.uuidString.lowercased()
        let work = FactDerivationAdapter.typedWorkKey(estateID: estateID, source: drawer)
        let shape = try #require(FactShapeCatalog.shapes.first?.id)
        let unaccepted = String(repeating: "ab", count: 32)
        let citing = TypedFactProgress(coveredRanges: [SourceByteRange(start: 0, end: text.utf8.count)],
                                       qualifiedExcludedShapes: [unaccepted: [shape]])
        #expect(citing.coverage.reason != nil)
        await #expect(throws: (any Error).self) {
            _ = try await FactDerivationAdapter.publishTyped(estateID: estateID, source: drawer, recipeID: recipeID,
                spec: self.spec(), library: nil, facts: [], progress: citing, store: store,
                derivations: derivations, now: self.now)
        }
        #expect(try await derivations.accepted(workKey: work) == nil, "nothing invalid is published")
        let plain = TypedFactProgress(coveredRanges: [SourceByteRange(start: 0, end: text.utf8.count)])
        _ = try await FactDerivationAdapter.publishTyped(estateID: estateID, source: drawer, recipeID: recipeID,
            spec: spec(), library: nil, facts: [], progress: plain, store: store, derivations: derivations,
            now: now.addingTimeInterval(1))
        #expect(try await derivations.accepted(workKey: work)?.outcome == .completeEmpty,
                "the same coverage without the citation publishes")
    }

    @Test("semantic template metadata participates in stable workflow identity")
    func capabilityAndQualifierMetadataChangeEffectiveRecipe() {
        let model = spec()
        func capability(_ template: String) -> FactShapeCapability {
            .init(shapeIDs: ["birthday"], languages: ["en"], textOnly: true, maximumInputTokens: 1024,
                supportedAssertionKinds: [.asserted], templateAdapterID: template)
        }
        let first = GeniusLocusKit.factWorkflowRecipe("base", spec: model, executionIdentity: "package",
            capabilities: [capability("template-v1")])
        #expect(first == GeniusLocusKit.factWorkflowRecipe(first, spec: model, executionIdentity: "package",
            capabilities: [capability("template-v1")]))
        #expect(first != GeniusLocusKit.factWorkflowRecipe("base", spec: model, executionIdentity: "package",
            capabilities: [capability("template-v2")]))
        #expect(first != GeniusLocusKit.factWorkflowRecipe("base", spec: model, executionIdentity: "different-precision",
            capabilities: [capability("template-v1")]))
        // A shaped extractor with no capabilities is not an unshaped one, and
        // a missing execution identity is not an empty one (2S21l: null, not "").
        #expect(GeniusLocusKit.factWorkflowRecipe("base", spec: model, capabilities: [])
            != GeniusLocusKit.factWorkflowRecipe("base", spec: model, capabilities: nil))
        #expect(GeniusLocusKit.factWorkflowRecipe("base", spec: model, executionIdentity: "")
            != GeniusLocusKit.factWorkflowRecipe("base", spec: model, executionIdentity: nil))
    }

    @Test("effective runtime and qualification changes reopen completed extraction debt")
    func executionIdentityReopensCompletedDebtButIdenticalActivationDoesNot() async throws {
        let (kit, handle) = try await openEstate(owner: "effective-identity")
        let drawer = try await capture(kit, handle, content: "A friendly hello.")
        let model = spec()
        func extractor(_ identity: String) -> ClosureFactExtractor {
            ClosureFactExtractor(spec: model, executionIdentity: identity) { request in
                FactExtractionResponse(sourceDigest: request.sourceDigest, providerID: model.providerID,
                    modelID: model.modelID, modelVersion: model.modelVersion, schemaVersion: model.schemaVersion, candidates: [])
            }
        }
        let q4 = extractor("immutable-package-q4-output1024")
        _ = try await kit.activateFactExtractor(q4, recipeID: "same-base", for: handle)
        #expect(try await kit.runFactExtractionBatch(handle, now: now).completedSources == 1)
        let estate = try await kit.estate(for: handle)
        #expect(try await estate.getDrawers(ids: [drawer.id]).first?.areFactsExtracted == true)
        #expect(try await kit.activateFactExtractor(q4, recipeID: "same-base", for: handle) == 0)
        #expect(try await estate.getDrawers(ids: [drawer.id]).first?.areFactsExtracted == true)
        #expect(try await kit.activateFactExtractor(extractor("immutable-package-q8-output2048"), recipeID: "same-base", for: handle) == 1)
        #expect(try await estate.getDrawers(ids: [drawer.id]).first?.areFactsExtracted == false)
        #expect(try await kit.runFactExtractionBatch(handle, now: now.addingTimeInterval(1)).completedSources == 1)
        let policy = FactQualificationPolicy(mode: .shadow, profileID: "profile", languages: ["en"], positiveThreshold: 0.9, negativeThreshold: 0.1)
        let qualifier = IdentityOnlyQualifier(executionIdentity: "classifier-package-v1")
        try await kit.activateFactQualifier(qualifier, policy: policy, languageHint: "en", for: handle)
        #expect(try await estate.getDrawers(ids: [drawer.id]).first?.areFactsExtracted == false)
        _ = try await kit.runFactExtractionBatch(handle, now: now.addingTimeInterval(2))
        #expect(try await estate.getDrawers(ids: [drawer.id]).first?.areFactsExtracted == true)
        try await kit.activateFactQualifier(qualifier, policy: policy, languageHint: "en", for: handle)
        #expect(try await estate.getDrawers(ids: [drawer.id]).first?.areFactsExtracted == true)
        let changed = FactQualificationPolicy(mode: .shadow, profileID: "profile", languages: ["en"], positiveThreshold: 0.8, negativeThreshold: 0.1)
        try await kit.activateFactQualifier(qualifier, policy: changed, languageHint: "en", for: handle)
        #expect(try await estate.getDrawers(ids: [drawer.id]).first?.areFactsExtracted == false)
    }
}

private struct IdentityOnlyQualifier: FactQualifier {
    let executionIdentity: String?
    let packageID = "classifier"
    let providerRecipeID = "classifier-recipe"
    let taskRecipeID = "classification"
    func qualify(_ request: FactQualificationRequest) async throws -> FactQualificationResult {
        .init(inputIdentity: request.inputIdentity, packageID: packageID, providerRecipeID: providerRecipeID,
            catalogID: request.source.catalogID, catalogVersion: request.catalogVersion, catalogDigest: request.catalogDigest,
            scores: request.labels.map { .init(shapeID: $0.id, score: 1) }, coveredSpans: request.source.request.eligibleSourceSpans, truncated: false)
    }
}
