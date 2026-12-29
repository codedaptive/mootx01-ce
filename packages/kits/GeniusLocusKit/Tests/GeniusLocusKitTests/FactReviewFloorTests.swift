import FactExtractionKit
import FactExtractionKitProviders
import Foundation
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
@_spi(Testing) @testable import GeniusLocusKit

/// Contract 2.0.0 C17 end to end through the duty: the judge's confidence is
/// the stored fact's confidence, the estate floor drops what is below it at
/// store time, every extracted fact is stored provisional, and accept and
/// decline settle it. Rust twin: `rust/tests/fact_review_floor_tests.rs`.
@Suite("FactReviewFloorTests")
struct FactReviewFloorTests {
    private let now = Date(timeIntervalSince1970: 1_700_000_000)

    private func openEstate(_ owner: String) async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let credentials = OwnerCredentials(ownerIdentifier: owner)
        let newDatabase = try await newEstateDatabase(storage)
        _ = try await LocusKit.Estate.create(storage: storage, owner: credentials, now: now)
        let handle = try await kit.open(storage: storage, owner: credentials, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        _ = try await GLKMigrationCatalog.createCurrentLayout(kit: kit, handle: handle, newDatabase: newDatabase, now: now)
        try await kit.permitFactExtractionForTesting(for: handle, now: now)
        return (kit, handle)
    }

    private func capture(_ kit: GeniusLocusKit, _ handle: EstateHandle, _ content: String) async throws -> Drawer {
        try await kit.capture(handle, CaptureFrame(content: content, channel: .typed, room: "facts",
            latticeAnchor: LatticeAnchor(udcCode: "000"), addedBy: "test", embeddingModelID: "test-v1", eventTime: now), now: now)
    }

    private let spec = FactExtractorModelSpec(providerID: "test-provider", modelID: "tiny-test", modelVersion: "q8",
        schemaVersion: "kgfact-extraction-v1", extractorKind: .specializedModel,
        maximumInputCharacters: 1_000_000, maximumFactsPerSource: 8)

    private struct AllTemplates: FactSpanListSelector {
        func split(text: String, maximumContentTokens: Int) async throws -> [FactTemplateSourceSpan] {
            [.init(text: text, startScalar: 0, endScalar: text.unicodeScalars.count)]
        }
        func find(text: String) async throws -> [FactTemplateFinding] {
            [FactTemplateFinding(template: "occupation", confidence: 0.75)]
        }
    }

    /// Scores Jane 0.9 and everyone else 0.4.
    private struct NameJudge: LocalScoringJudge {
        func score(_ candidate: FactJudgeCandidate, spanText: String) async throws -> Double {
            candidate.fields["subject"] == "Jane" ? 0.9 : 0.4
        }
    }

    private func occupationExtractor(defaultCut: Double? = nil) throws -> SelectedTinyFactExtractor {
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
            digest: "review-floor-library")
        return SelectedTinyFactExtractor(spec: spec, library: library, selector: AllTemplates(), judge: NameJudge(),
                                         defaultConfidenceFloor: defaultCut) { _, _ in
            #"{"occupation":[{"subject":"Jane","value":"engineer","qualifier":"Acme"},{"subject":"Bob","value":"nurse","qualifier":"Mercy"}]}"#
        }
    }

    private func drain(_ kit: GeniusLocusKit, _ handle: EstateHandle) async throws -> FactExtractionBatchResult {
        var last = FactExtractionBatchResult(completedSources: 0, factsFiled: 0, candidatesRejected: 0, skippedSources: 0, failedSources: 0)
        var rejected = 0, filed = 0
        for index in 0..<16 where filed == 0 {
            last = try await kit.runFactExtractionBatch(handle, now: now.addingTimeInterval(Double(index)))
            filed += last.factsFiled; rejected += last.candidatesRejected
            if last.completedSources > 0 || last.failedSources > 0 { break }
        }
        return FactExtractionBatchResult(completedSources: last.completedSources, factsFiled: filed,
            candidatesRejected: rejected, skippedSources: last.skippedSources, failedSources: last.failedSources)
    }

    @Test("the floor is 0 until set, accepts [0, 1] and refuses anything else")
    func floorSetting() async throws {
        let (kit, handle) = try await openEstate("floor-setting")
        #expect(try await kit.provisionedFactConfidenceFloor(for: handle) == 0)
        try await kit.provisionFactConfidenceFloor(0.5, for: handle, now: Date(timeIntervalSince1970: 1_700_000_000))
        #expect(try await kit.provisionedFactConfidenceFloor(for: handle) == 0.5)
        try await kit.provisionFactConfidenceFloor(1, for: handle, now: Date(timeIntervalSince1970: 1_700_000_000))
        #expect(try await kit.provisionedFactConfidenceFloor(for: handle) == 1)
        for bad in [-0.01, 1.01, .nan, .infinity] {
            await #expect(throws: GeniusLocusKitError.self) { try await kit.provisionFactConfidenceFloor(bad, for: handle, now: Date(timeIntervalSince1970: 1_700_000_000)) }
        }
        #expect(try await kit.provisionedFactConfidenceFloor(for: handle) == 1)
        let table = try await kit.preferenceTable(for: handle)
        #expect(try await table.setting("fact_confidence_floor") == "1.0")
        try await table.setSetting("fact_confidence_floor", to: "not a number", now: Date(timeIntervalSince1970: 1_700_000_000))
        #expect(try await kit.provisionedFactConfidenceFloor(for: handle) == 0, "an unreadable value reads as the default")
        #expect(GeniusLocusKit.factConfidenceFloorText(0) == "0.0" && GeniusLocusKit.factConfidenceFloorText(0.35) == "0.35")
    }

    @Test("judge confidence is stored, the floor drops what is below it, and every stored fact is provisional")
    func judgedFloorProvisional() async throws {
        let (kit, handle) = try await openEstate("judged-floor")
        let drawer = try await capture(kit, handle, "Jane is an engineer at Acme. Bob is a nurse at Mercy.")
        try await kit.provisionFactConfidenceFloor(0.5, for: handle, now: Date(timeIntervalSince1970: 1_700_000_000))
        _ = try await kit.activateFactExtractor(try occupationExtractor(), recipeID: "review-floor", for: handle)
        let report = try await drain(kit, handle)
        #expect(report.factsFiled == 1 && report.failedSources == 0)
        #expect(report.candidatesRejected == 1, "Bob's 0.4 is below the floor")
        let facts = try await kit.recallKGFacts(handle).filter { $0.sourceDrawerID == drawer.id && $0.predicate == "works_at" }
        let fact = try #require(facts.first)
        #expect(facts.count == 1 && fact.subject.lowercased() == "jane")
        #expect(fact.isProvisional)
        #expect(fact.confidenceBand == .high)
        let page = try await kit.queryFacts(FactQuery(catalogID: FactShapeCatalog.catalogID, predicateIDs: ["works_at"],
            scope: .sourceIDs([drawer.id]), modalities: [.factual, .quoted], limit: 10, reviewState: .provisional), in: handle)
        let payload = try #require(page.facts.first?.canonicalValue.templatePayload)
        #expect(payload.confidence == 0.9 && payload.finderConfidence == 0.75)
    }

    /// Rust: `an_unset_floor_takes_the_judge_packages_default_cut_and_a_set_floor_wins`.
    @Test("an unset floor takes the judge package's default cut; a floor the estate sets wins, even 0")
    func unsetFloorTakesTheJudgeDefaultCut() async throws {
        let text = "Jane is an engineer at Acme. Bob is a nurse at Mercy."
        // Unset: the judge's default cut 0.5 drops Bob's 0.4.
        let (kit, handle) = try await openEstate("default-cut")
        #expect(try await kit.storedFactConfidenceFloor(for: handle) == nil)
        _ = try await capture(kit, handle, text)
        _ = try await kit.activateFactExtractor(try occupationExtractor(defaultCut: 0.5), recipeID: "default-cut", for: handle)
        let unset = try await drain(kit, handle)
        #expect(unset.factsFiled == 1 && unset.candidatesRejected == 1)
        // Set, even to 0: the estate's floor wins over the package's default.
        let (setKit, setHandle) = try await openEstate("default-cut-set")
        try await setKit.provisionFactConfidenceFloor(0, for: setHandle, now: Date(timeIntervalSince1970: 1_700_000_000))
        #expect(try await setKit.storedFactConfidenceFloor(for: setHandle) == 0)
        _ = try await capture(setKit, setHandle, text)
        _ = try await setKit.activateFactExtractor(try occupationExtractor(defaultCut: 0.5), recipeID: "default-cut", for: setHandle)
        let set = try await drain(setKit, setHandle)
        #expect(set.factsFiled == 2 && set.candidatesRejected == 0)
        // A cut with no judge is no cut.
        #expect(SelectedTinyFactExtractor(spec: spec, library: try occupationExtractor().library, selector: AllTemplates(),
                                          defaultConfidenceFloor: 0.5) { _, _ in "" }.defaultConfidenceFloor == nil)
    }

    @Test("an untyped extractor's candidates below the floor are dropped as below_floor")
    func untypedFloor() async throws {
        let (kit, handle) = try await openEstate("untyped-floor")
        let source = "Jack's birthday is June 20th. Jack likes tea."
        _ = try await capture(kit, handle, source)
        try await kit.provisionFactConfidenceFloor(0.5, for: handle, now: Date(timeIntervalSince1970: 1_700_000_000))
        let model = spec
        _ = try await kit.activateFactExtractor(ClosureFactExtractor(spec: model) { request in
            FactExtractionResponse(sourceDigest: request.sourceDigest, providerID: model.providerID, modelID: model.modelID,
                modelVersion: model.modelVersion, schemaVersion: model.schemaVersion, candidates: [
                    FactCandidate(subject: "Jack", predicate: "birthday", object: "June 20th",
                                  evidenceQuote: "Jack's birthday is June 20th.", confidence: 0.97),
                    FactCandidate(subject: "Jack", predicate: "likes", object: "tea",
                                  evidenceQuote: "Jack likes tea.", confidence: 0.3)])
        }, recipeID: "untyped-floor", for: handle)
        let report = try await kit.runFactExtractionBatch(handle, now: now)
        #expect(report.factsFiled == 1 && report.candidatesRejected == 1)
        let fact = try #require(try await kit.recallKGFacts(handle).first)
        #expect(fact.predicate == "birthday" && fact.isProvisional && fact.confidenceBand == .certain)
    }

    @Test("a chunk that fills its fact budget is subdivided even when the floor drops some of it")
    func budgetIsJudgedBeforeTheFloor() async throws {
        let (kit, handle) = try await openEstate("budget-before-floor")
        _ = try await capture(kit, handle, "Jack's birthday is June 20th. Jack likes tea.")
        try await kit.provisionFactConfidenceFloor(0.5, for: handle, now: Date(timeIntervalSince1970: 1_700_000_000))
        let model = FactExtractorModelSpec(providerID: spec.providerID, modelID: spec.modelID, modelVersion: spec.modelVersion,
            schemaVersion: spec.schemaVersion, extractorKind: spec.extractorKind, maximumInputCharacters: 16_384,
            maximumFactsPerSource: 2)
        _ = try await kit.activateFactExtractor(ClosureFactExtractor(spec: model) { request in
            FactExtractionResponse(sourceDigest: request.sourceDigest, providerID: model.providerID, modelID: model.modelID,
                modelVersion: model.modelVersion, schemaVersion: model.schemaVersion, candidates: [
                    FactCandidate(subject: "Jack", predicate: "birthday", object: "June 20th",
                                  evidenceQuote: "Jack's birthday is June 20th.", confidence: 0.97),
                    FactCandidate(subject: "Jack", predicate: "likes", object: "tea",
                                  evidenceQuote: "Jack likes tea.", confidence: 0.4)])
        }, recipeID: "budget-before-floor", for: handle)
        let report = try await kit.runFactExtractionBatch(handle, now: now)
        // Two candidates fill the budget of two: the chunk is subdivided, nothing is filed.
        #expect(report.failedSources == 1 && report.factsFiled == 0)
        #expect(try await kit.recallKGFacts(handle).isEmpty)
    }

    @Test("accept clears provisional, decline retires with the reason, and neither touches a non-provisional fact")
    func acceptAndDecline() async throws {
        let (kit, handle) = try await openEstate("accept-decline")
        let source = "Jack's birthday is June 20th. Jill's birthday is May 2nd."
        let drawer = try await capture(kit, handle, source)
        let model = spec
        _ = try await kit.activateFactExtractor(ClosureFactExtractor(spec: model) { request in
            FactExtractionResponse(sourceDigest: request.sourceDigest, providerID: model.providerID, modelID: model.modelID,
                modelVersion: model.modelVersion, schemaVersion: model.schemaVersion, candidates: [
                    FactCandidate(subject: "Jack", predicate: "birthday", object: "June 20th",
                                  evidenceQuote: "Jack's birthday is June 20th.", confidence: 0.5),
                    FactCandidate(subject: "Jill", predicate: "birthday", object: "May 2nd",
                                  evidenceQuote: "Jill's birthday is May 2nd.", confidence: 0.5)])
        }, recipeID: "accept-decline", for: handle)
        #expect(try await kit.runFactExtractionBatch(handle, now: now).factsFiled == 2)
        let extracted = try await kit.recallKGFacts(handle)
        let jack = try #require(extracted.first { $0.subject == "Jack" })
        let jill = try #require(extracted.first { $0.subject == "Jill" })
        #expect(jack.isProvisional && jill.isProvisional)

        try await kit.acceptKGFact(handle, rowID: jack.id, changedBy: "reviewer", now: now)
        let accepted = try #require(try await kit.recallKGFacts(handle).first { $0.id == jack.id })
        #expect(!accepted.isProvisional && accepted.operationalBitmap == jack.operationalBitmap & ~KGFact.provisionalMask)
        await #expect(throws: GeniusLocusKitError.factNotProvisional(factID: jack.id)) {
            try await kit.acceptKGFact(handle, rowID: jack.id, changedBy: "reviewer", now: now)
        }
        await #expect(throws: GeniusLocusKitError.factNotProvisional(factID: jack.id)) {
            try await kit.declineKGFact(handle, rowID: jack.id, changedBy: "reviewer", now: now)
        }

        try await kit.declineKGFact(handle, rowID: jill.id, changedBy: "reviewer", note: "wrong person", now: now)
        #expect(try await kit.recallKGFacts(handle).contains { $0.id == jill.id } == false)
        let store = try await kit.ensureKGStore(for: handle, now: now)
        let events = try await store.auditEventsForRow(RowKeyDerivation.deterministicRowKey(from: jill.id))
        #expect(events.last?.verb == "retract" && events.last?.reason == "declined: wrong person")
        #expect(GeniusLocusKit.declineReason(note: nil) == "declined")

        let manual = try await kit.captureKGFact(handle, subject: "Jack", predicate: "lives_in", object: "Oslo",
                                                 sourceDrawerID: drawer.id, now: now)
        #expect(!manual.isProvisional)
        await #expect(throws: GeniusLocusKitError.factNotProvisional(factID: manual.id)) {
            try await kit.acceptKGFact(handle, rowID: manual.id, changedBy: "reviewer", now: now)
        }
    }
}
