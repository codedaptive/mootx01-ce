// FactExtractionDutyTests+PublicationGuard.swift
// FactExtractionDutyTests: the source changes between inference and publication (suite declared in FactExtractionDutyTests.swift).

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
    // MARK: - Publication guard: the source changes while the model runs

    /// A change made to the source drawer from inside the model call, so it
    /// lands between inference and publication. Mirrors the Rust adapter tests
    /// `sqlite_typed_artifact_metadata_acceptance_and_historical_source` (trust
    /// re-grade refuses) and `sqlite_typed_publication_admits_a_state_change_during_inference`
    /// (Contest still publishes).
    enum MidExtractionChange: String, Sendable, CustomTestStringConvertible {
        case trustRegrade, sensitivityRaise, provenanceChange, contest
        var kind: MutationKind {
            switch self {
            case .trustRegrade: .correctTrust(.derived)
            case .sensitivityRaise: .correctSensitivity(.elevated)
            // Confirmation lives in the provenance bitmap (bits 18-23) and
            // leaves the adjective bitmap alone, so it isolates provenance.
            case .provenanceChange: .confirm
            case .contest: .contest
            }
        }
        var testDescription: String { rawValue }
    }

    private struct MidExtractionRun {
        let kit: GeniusLocusKit
        let handle: EstateHandle
        let before: Drawer
        let after: Drawer
        let latch: Latch
        let firstFiled: Int
        /// Sources the first publication attempt refused (`refusedSources`).
        let firstRefused: Int
        let factsAfterFirst: [KGFact]
    }

    /// Captures one source, activates an extractor whose model call applies
    /// `change` to that source once, and runs batches until the first
    /// publication attempt settles: facts filed, or the source refused (a
    /// per-source outcome in both ports, never a thrown batch). `typed` drives
    /// the typed (template) publication closure; otherwise the untyped one.
    private func extractWhileChanging(_ change: MidExtractionChange, typed: Bool,
                                      before preparing: [MutationKind] = []) async throws -> MidExtractionRun {
        let (kit, handle) = try await openEstate(owner: "mid-extraction-\(change.rawValue)-\(typed)")
        let latch = Latch()
        let model = spec()
        // `preparing` mutates the source after capture and before the model
        // runs, so the snapshot the batch reads already carries it.
        func source(_ content: String) async throws -> Drawer {
            let captured = try await capture(kit, handle, content: content)
            for kind in preparing { try await kit.mutate(handle, MutateFrame(rowID: captured.id, kind: kind), now: now) }
            return try #require(try await kit.estate(for: handle).getDrawers(ids: [captured.id]).first)
        }
        let before: Drawer
        if typed {
            before = try await source("Jane is an engineer at Acme.")
            let sourceID = before.id
            let library = try FactTemplateLibrary(definitions: [JSONDecoder().decode(FactTemplateDefinition.self,
                from: JSONSerialization.data(withJSONObject: [
                    "schema_version": 2, "template": "occupation", "parent": "Routine Activities", "shape": "factoid", "bit": 9,
                    "fields": ["subject", "value", "qualifier"],
                    "field_types": ["subject": "string", "value": "string", "qualifier": "string"],
                    "required_fields": ["subject", "value"],
                    "variants": [String: Any](), "fixed": [String: Any](), "extras": [String](),
                    "slot_map": ["subject": ["subject"], "value": ["role", "employer"], "qualifier": ["employer"]],
                    "projection": ["subject": ["subject"], "predicates": [["predicate": "works_at", "object": "qualifier"],
                                                                         ["predicate": "has_role", "object": "value"]]]] as [String: Any]))],
                digest: "mid-extraction-library")
            let wide = FactExtractorModelSpec(providerID: model.providerID, modelID: model.modelID,
                modelVersion: model.modelVersion, schemaVersion: model.schemaVersion, extractorKind: model.extractorKind,
                maximumInputCharacters: 1_000_000, maximumFactsPerSource: model.maximumFactsPerSource)
            let extractor = SelectedTinyFactExtractor(spec: wide, library: library,
                selector: AllTemplates(templates: ["occupation"])) { _, _ in
                if await latch.fire() { try await kit.mutate(handle, MutateFrame(rowID: sourceID, kind: change.kind), now: now) }
                return #"{"occupation":[{"subject":"Jane","value":"engineer","qualifier":"Acme"}]}"#
            }
            _ = try await kit.activateFactExtractor(extractor, recipeID: "mid-extraction-typed", for: handle)
        } else {
            let text = "Jack's birthday is June 20th."
            before = try await source(text)
            let sourceID = before.id
            let extractor = ClosureFactExtractor(spec: model) { request in
                if await latch.fire() { try await kit.mutate(handle, MutateFrame(rowID: sourceID, kind: change.kind), now: now) }
                return FactExtractionResponse(sourceDigest: request.sourceDigest,
                    providerID: model.providerID, modelID: model.modelID,
                    modelVersion: model.modelVersion, schemaVersion: model.schemaVersion,
                    candidates: [FactCandidate(subject: "Jack", predicate: "birthday", object: "June 20th",
                        evidenceQuote: text, confidence: 0.97, searchAliases: [])])
            }
            _ = try await kit.activateFactExtractor(extractor, recipeID: "mid-extraction-untyped", for: handle)
        }
        // The typed duty may need several passes before it reaches
        // publication; stop at the first pass that files or refuses.
        var filed = 0, refused = 0
        for index in 0..<16 where filed == 0 && refused == 0 {
            let report = try await kit.runFactExtractionBatch(handle, now: now.addingTimeInterval(Double(index)))
            filed += report.factsFiled; refused += report.refusedSources
        }
        let estate = try await kit.estate(for: handle)
        let after = try #require(try await estate.getDrawers(ids: [before.id]).first)
        return MidExtractionRun(kit: kit, handle: handle, before: before, after: after, latch: latch, firstFiled: filed,
            firstRefused: refused, factsAfterFirst: try await estate.kgFacts(sourceDrawerIDEq: before.id))
    }

    /// The facts the accepted derivation artifact staged for `sourceID`, decoded
    /// from its `facts-v1` (untyped) or `canonical-facts-v1` (typed) part.
    private func stagedFacts(_ kit: GeniusLocusKit, _ handle: EstateHandle, sourceID: String) async throws -> [KGFact] {
        let result = try #require(try await kit.acceptedFactDerivation(handle, sourceID: sourceID))
        let storage = try #require(await kit.storages[handle])
        let source = try #require(try await kit.estate(for: handle).getDrawers(ids: [sourceID]).first)
        let work = result.workKey
        let preparation = try await DerivationStore(storage: storage).prepare(resultID: result.resultID,
            source: .init(revision: work.sourceRevision, text: source.content, eligible: source.isFactExtractionSource),
            policy: .init(taskID: work.taskID, semanticRecipeID: work.semanticRecipeID, catalogID: work.catalogID,
                targetPolicyRevision: work.targetPolicyRevision, qualityRanks: [result.qualityProfileID: 1]),
            validateArtifacts: { _, _, _ in true })
        let artifacts = try #require(preparation.prepared?.artifacts)
        if let bytes = artifacts["facts-v1"] { return try JSONDecoder().decode([KGFact].self, from: bytes) }
        return try JSONDecoder().decode(TypedFactArtifact.self, from: try #require(artifacts["canonical-facts-v1"])).facts
    }

    /// The staged artifact records the source's adjective bitmap (state field
    /// included) and provenance exactly as the stored rows carry them, which
    /// the derivation receiver compares: both come from the source row the
    /// publication transaction guarded, even after a state change during
    /// inference (Contest).
    private func expectStagedAsStored(_ run: MidExtractionRun) async throws {
        let estate = try await run.kit.estate(for: run.handle)
        let stored = Dictionary(uniqueKeysWithValues: try await estate.kgFacts(sourceDrawerIDEq: run.before.id).map { ($0.id, $0) })
        let staged = try await stagedFacts(run.kit, run.handle, sourceID: run.before.id)
        #expect(!staged.isEmpty)
        for fact in staged {
            let row = try #require(stored[fact.id])
            #expect(fact.adjectiveBitmap == row.adjectiveBitmap)
            #expect(fact.provenanceBitmap == row.provenanceBitmap)
            // Neither source here is superseded, so normalization keeps the
            // drawer's adjective bitmap as it is.
            #expect(fact.adjectiveBitmap == run.after.adjectiveBitmap)
            #expect(fact.provenanceBitmap == run.after.provenance)
        }
    }

    /// Refusal: the pass that saw the change counts the source refused, files
    /// no fact and records the reason; the source's debt stays open, and the
    /// next pass re-runs inference and publishes facts carrying the source's
    /// current access metadata.
    private func expectRefusedThenRepublished(_ run: MidExtractionRun) async throws {
        #expect(run.firstFiled == 0 && run.firstRefused == 1, "the publication guard refuses the stale access policy")
        #expect(run.factsAfterFirst.isEmpty, "a refused publication files no fact")
        #expect(try await unacceptedFactResults(run.kit, run.handle, sourceID: run.before.id) == 0,
            "a refused publication leaves no staged result behind")
        #expect(try await checkpointReason(run.kit, run.handle, sourceID: run.before.id) == FactPublicationRefusal.reason)
        let estate = try await run.kit.estate(for: run.handle)
        #expect(try await estate.countFactExtractionDebt() == 1)
        let callsBeforeRetry = await run.latch.calls
        var filed = 0
        for index in 16..<32 where filed == 0 {
            filed += try await run.kit.runFactExtractionBatch(run.handle,
                now: now.addingTimeInterval(Double(index))).factsFiled
        }
        #expect(filed > 0)
        let facts = try await estate.kgFacts(sourceDrawerIDEq: run.before.id)
        #expect(!facts.isEmpty)
        let mask = ~FactDerivationAdapter.stateFieldMask
        #expect(facts.allSatisfy { $0.provenanceBitmap == run.after.provenance
            && $0.adjectiveBitmap & mask == run.after.adjectiveBitmap & mask })
        #expect(await run.latch.calls > callsBeforeRetry, "the retry re-runs inference rather than republishing stale facts")
        try await expectStagedAsStored(run)
    }

    @Test("a trust re-grade between extraction and publication refuses; no fact is filed", arguments: [false, true])
    func trustRegradeDuringExtractionRefuses(typed: Bool) async throws {
        let run = try await extractWhileChanging(.trustRegrade, typed: typed)
        #expect(run.before.trust != run.after.trust && run.after.trust == .derived)
        #expect(run.before.provenance == run.after.provenance)
        try await expectRefusedThenRepublished(run)
    }

    @Test("a sensitivity raise between extraction and publication refuses", arguments: [false, true])
    func sensitivityRaiseDuringExtractionRefuses(typed: Bool) async throws {
        let run = try await extractWhileChanging(.sensitivityRaise, typed: typed)
        #expect(run.before.adjectiveSensitivity == .normal && run.after.adjectiveSensitivity == .elevated)
        #expect(run.before.provenance == run.after.provenance)
        try await expectRefusedThenRepublished(run)
    }

    @Test("a provenance change between extraction and publication refuses", arguments: [false, true])
    func provenanceChangeDuringExtractionRefuses(typed: Bool) async throws {
        let run = try await extractWhileChanging(.provenanceChange, typed: typed)
        #expect(run.before.provenance != run.after.provenance)
        #expect(run.before.adjectiveBitmap == run.after.adjectiveBitmap, "confirm changes provenance only")
        try await expectRefusedThenRepublished(run)
    }

    @Test("a typed source whose publication was refused and discarded still reports partial coverage")
    func refusedAndDiscardedPublicationKeepsPartialCoverage() async throws {
        let run = try await extractWhileChanging(.trustRegrade, typed: true)
        #expect(run.firstRefused == 1)
        #expect(try await unacceptedFactResults(run.kit, run.handle, sourceID: run.before.id) == 0, "the publication was discarded")
        // The publishing chunk left its attempt record, covering the whole source.
        #expect(try await attemptRecords(run.kit, run.handle, sourceID: run.before.id).contains { record in
            record.coverage.coveredRangesByShape.values.contains { $0.contains { $0.end == run.before.content.utf8.count } }
        })
        let coverage = try await run.kit.factQueryCoverage(FactQuery(catalogID: FactShapeCatalog.catalogID,
            predicateIDs: ["works_at"], limit: 10), in: run.handle)
        #expect(coverage.partial == 1 && coverage.deferred == 0 && coverage.legacyUnknown == 0 && !coverage.complete)
    }

    @Test("a state change (Contest) between extraction and publication still publishes", arguments: [false, true])
    func contestDuringExtractionPublishes(typed: Bool) async throws {
        // A non-zero trust and provenance on the source before inference, so
        // the staged-artifact check below proves the staging normalization.
        let run = try await extractWhileChanging(.contest, typed: typed, before: [.correctTrust(.observed), .confirm])
        #expect(run.before.trust == .observed && run.before.provenance != 0)
        #expect(run.before.state == .active && run.after.state == .contested)
        let mask = ~FactDerivationAdapter.stateFieldMask
        #expect(run.before.adjectiveBitmap & mask == run.after.adjectiveBitmap & mask)
        #expect(run.before.provenance == run.after.provenance)
        #expect(run.firstRefused == 0 && run.firstFiled > 0, "the state field is outside the access check")
        #expect(!run.factsAfterFirst.isEmpty)
        #expect(try await unacceptedFactResults(run.kit, run.handle, sourceID: run.before.id) == 0,
            "the declined attempt's staged result is discarded once the re-stage publishes")
        try await expectStagedAsStored(run)
    }
}
