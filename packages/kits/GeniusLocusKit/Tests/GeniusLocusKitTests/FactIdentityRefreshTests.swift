import FactExtractionKit
import FactExtractionKitProviders
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
@_spi(Testing) @testable import GeniusLocusKit

/// The identity refresh (LOCUSKIT_SPEC § FACT_EXTRACTION, Identity refresh):
/// a re-extraction that produces a claim already stored keeps
/// the stored row, refreshed in place. Rust twin: `tests/fact_identity_refresh_tests.rs`.
@Suite("Fact identity refresh on re-extraction", .serialized)
struct FactIdentityRefreshTests {
    private let now = Date(timeIntervalSince1970: 1_700_000_000)
    private static let text = "Jack's birthday is June 20th. Riley works in Toronto."
    private static let birthday = "Jack's birthday is June 20th."
    private static let work = "Riley works in Toronto."

    private func openEstate(_ owner: String) async throws -> (GeniusLocusKit, EstateHandle, InMemoryStorage) {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let credentials = OwnerCredentials(ownerIdentifier: owner)
        let newDatabase = try await newEstateDatabase(storage)
        _ = try await LocusKit.Estate.create(storage: storage, owner: credentials, now: now)
        let handle = try await kit.open(storage: storage, owner: credentials,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        _ = try await GLKMigrationCatalog.createCurrentLayout(kit: kit, handle: handle, newDatabase: newDatabase, now: now)
        try await kit.permitFactExtractionForTesting(for: handle, now: now)
        return (kit, handle, storage)
    }

    private func spec(_ modelID: String) -> FactExtractorModelSpec {
        FactExtractorModelSpec(providerID: "refresh-test-provider", modelID: modelID,
            modelVersion: "1", schemaVersion: "kgfact-extraction-v1",
            extractorKind: .specializedModel, maximumInputCharacters: 16_384,
            maximumFactsPerSource: 8)
    }

    /// An extractor that returns the birthday claim at `birthday` confidence
    /// and, when `work` is set, the work claim at that confidence.
    private func extractor(_ model: FactExtractorModelSpec, birthday: Double?, work: Double?) -> ClosureFactExtractor {
        ClosureFactExtractor(spec: model) { request in
            var candidates: [FactCandidate] = []
            if let birthday {
                candidates.append(FactCandidate(subject: "Jack", predicate: "birthday", object: "June 20th",
                    evidenceQuote: Self.birthday, confidence: birthday))
            }
            if let work {
                candidates.append(FactCandidate(subject: "Riley", predicate: "works-in", object: "Toronto",
                    evidenceQuote: Self.work, confidence: work))
            }
            return FactExtractionResponse(sourceDigest: request.sourceDigest, providerID: model.providerID,
                modelID: model.modelID, modelVersion: model.modelVersion, schemaVersion: model.schemaVersion,
                candidates: candidates)
        }
    }

    private func capture(_ kit: GeniusLocusKit, _ handle: EstateHandle) async throws -> Drawer {
        try await kit.capture(handle, CaptureFrame(content: Self.text, channel: .typed, room: "refresh",
            latticeAnchor: LatticeAnchor(udcCode: "000"), addedBy: "refresh-test", embeddingModelID: "test-v1",
            eventTime: now), now: now)
    }

    /// Runs one extraction pass under a new recipe.
    private func pass(_ kit: GeniusLocusKit, _ handle: EstateHandle, model: String, recipe: String,
                      birthday: Double?, work: Double?, at offset: TimeInterval) async throws {
        _ = try await kit.activateFactExtractor(extractor(spec(model), birthday: birthday, work: work),
            recipeID: recipe, for: handle)
        let report = try await kit.runFactExtractionBatch(handle, now: now.addingTimeInterval(offset))
        #expect(report.completedSources == 1)
    }

    private func rows(_ storage: InMemoryStorage, sourceID: String) async throws -> [StorageRow] {
        try await storage.rowStore.query(table: "kg_facts",
            where: .eq(Column(table: "kg_facts", name: "sourceDrawerID"), .text(sourceID)),
            orderBy: [], limit: nil, offset: nil)
    }

    private func row(_ rows: [StorageRow], subject: String) throws -> StorageRow {
        try #require(rows.first { $0["subject"] == .text(subject) })
    }

    private func text(_ row: StorageRow, _ column: String) -> String {
        if case .text(let value)? = row[column] { return value }
        return ""
    }

    private func int(_ row: StorageRow, _ column: String) -> Int64 {
        switch row[column] {
        case .int(let value)?, .bitmap(let value)?: return value
        default: return -1
        }
    }

    private func refreshEvents(_ kit: GeniusLocusKit, _ handle: EstateHandle, factID: String) async throws -> [AuditEvent] {
        let store = try await kit.ensureKGStore(for: handle, now: now)
        return try await store.auditEventsForRow(RowKeyDerivation.deterministicRowKey(from: factID))
            .filter { $0.reason?.hasPrefix("refreshed by grounded extraction generation") == true }
    }

    @Test("an identical fact under a new recipe keeps its id and tunnels, takes the new confidence and recipe metadata, and gains one audit entry")
    func newRecipeRefreshesInPlace() async throws {
        let (kit, handle, storage) = try await openEstate("refresh-in-place")
        let source = try await capture(kit, handle)
        try await pass(kit, handle, model: "first", recipe: "first-recipe", birthday: 0.5, work: nil, at: 0)
        let before = try row(try await rows(storage, sourceID: source.id), subject: "Jack")
        let id = text(before, "id")
        #expect(KGConfidenceBand(rawValue: Int((int(before, "operationalBitmap") >> 10) & 7)) == .low)
        let store = try await kit.ensureKGStore(for: handle, now: now)
        try await store.addTunnel(Tunnel(id: "refresh-tunnel", sourceWing: "w", sourceRoom: "refresh",
            sourceDrawerId: source.id, targetWing: "w", targetRoom: "refresh", targetDrawerId: id,
            label: "about the birthday", addedBy: "refresh-test", filedAt: now))

        try await pass(kit, handle, model: "second", recipe: "second-recipe", birthday: 0.97, work: nil, at: 10)
        let after = try await rows(storage, sourceID: source.id)
        #expect(after.count == 1, "no second row and nothing retired")
        let refreshed = try row(after, subject: "Jack")
        #expect(text(refreshed, "id") == id)
        #expect(int(refreshed, "adjectiveBitmap") & 63 == 0, "still active")
        #expect(KGConfidenceBand(rawValue: Int((int(refreshed, "operationalBitmap") >> 10) & 7)) == .certain)
        #expect(int(refreshed, "operationalBitmap") & KGFact.provisionalMask != 0, "still provisional: never reviewed")
        #expect(text(refreshed, "extractorModelID") == "second")
        let accepted = try #require(try await kit.acceptedFactDerivation(handle, sourceID: source.id))
        #expect(accepted.providerRecipeID == (await kit.factExtractorRecipeIDs[handle]))
        #expect(text(refreshed, "derivation_result_id") == accepted.resultID)
        #expect(try await store.getTunnel(id: "refresh-tunnel")?.targetDrawerId == id)
        let served = try await kit.estate(for: handle).allKGFacts().filter { $0.sourceDrawerID == source.id }
        #expect(served.map(\.id) == [id])
        let events = try await refreshEvents(kit, handle, factID: id)
        #expect(events.count == 1)
        let reason = try #require(events.first?.reason)
        // The whole text, as Rust `refresh_reason` writes it.
        let firstResult = text(before, "derivation_result_id")
        #expect(reason == "refreshed by grounded extraction generation: result \(firstResult) -> \(accepted.resultID),"
            + " confidence band 1 -> 6, extractor refresh-test-provider|first|1|kgfact-extraction-v1"
            + " -> refresh-test-provider|second|1|kgfact-extraction-v1")
    }

    @Test("a reviewed fact keeps its review outcome through a refresh")
    func reviewedFactKeepsItsOutcome() async throws {
        let (kit, handle, storage) = try await openEstate("refresh-reviewed")
        let source = try await capture(kit, handle)
        try await pass(kit, handle, model: "first", recipe: "first-recipe", birthday: 0.5, work: nil, at: 0)
        let id = text(try row(try await rows(storage, sourceID: source.id), subject: "Jack"), "id")
        try await kit.acceptKGFact(handle, rowID: id, changedBy: "reviewer", now: now.addingTimeInterval(5))

        try await pass(kit, handle, model: "second", recipe: "second-recipe", birthday: 0.97, work: nil, at: 10)
        let refreshed = try row(try await rows(storage, sourceID: source.id), subject: "Jack")
        #expect(text(refreshed, "id") == id)
        #expect(int(refreshed, "operationalBitmap") & KGFact.provisionalMask == 0, "the accept survives")
        #expect(KGConfidenceBand(rawValue: Int((int(refreshed, "operationalBitmap") >> 10) & 7)) == .certain)
    }

    @Test("a withdrawn fact stays withdrawn and is not filed again")
    func withdrawnFactStaysWithdrawn() async throws {
        let (kit, handle, storage) = try await openEstate("refresh-withdrawn")
        let source = try await capture(kit, handle)
        try await pass(kit, handle, model: "first", recipe: "first-recipe", birthday: 0.5, work: nil, at: 0)
        let before = try row(try await rows(storage, sourceID: source.id), subject: "Jack")
        let id = text(before, "id")
        try await kit.declineKGFact(handle, rowID: id, changedBy: "reviewer", now: now.addingTimeInterval(5))
        let declined = try row(try await rows(storage, sourceID: source.id), subject: "Jack")

        try await pass(kit, handle, model: "second", recipe: "second-recipe", birthday: 0.97, work: nil, at: 10)
        let after = try await rows(storage, sourceID: source.id)
        #expect(after.count == 1, "the claim is not filed again under a new id")
        let kept = try row(after, subject: "Jack")
        #expect(text(kept, "id") == id)
        #expect(int(kept, "adjectiveBitmap") & 63 == Int64(State.withdrawn.rawValue))
        #expect(kept.values == declined.values, "a withdrawn row is never written")
        #expect(try await refreshEvents(kit, handle, factID: id).isEmpty)
    }

    @Test("an omitted fact survives unchanged, and a fact cut by the floor stops being served")
    func omittedAndFloorCutFactsSurvive() async throws {
        let (kit, handle, storage) = try await openEstate("refresh-omitted")
        let source = try await capture(kit, handle)
        try await pass(kit, handle, model: "first", recipe: "first-recipe", birthday: 0.7, work: 0.7, at: 0)
        let before = try await rows(storage, sourceID: source.id)
        let work = try row(before, subject: "Riley")
        let birthdayID = text(try row(before, subject: "Jack"), "id")

        // The second pass judges the work claim under the floor: it is cut
        // before staging, so its stored row is omitted, not retracted.
        try await kit.provisionFactConfidenceFloor(0.6, for: handle, now: Date(timeIntervalSince1970: 1_700_000_000))
        try await pass(kit, handle, model: "second", recipe: "second-recipe", birthday: 0.97, work: 0.3, at: 10)
        let after = try await rows(storage, sourceID: source.id)
        #expect(after.count == 2)
        let kept = try row(after, subject: "Riley")
        #expect(kept.values == work.values, "the omitted row is neither retired nor rewritten")
        let served = try await kit.estate(for: handle).allKGFacts().filter { $0.sourceDrawerID == source.id }
        #expect(served.map(\.id) == [birthdayID], "the floor-cut fact is no longer served; the refreshed one is")
    }

    @Test("a replay of the same recipe after a refresh is a no-op: retained, no write, no audit entry")
    func sameRecipeReplayIsANoOp() async throws {
        let (kit, handle, storage) = try await openEstate("refresh-replay")
        let source = try await capture(kit, handle)
        let first = spec("first")
        _ = try await kit.activateFactExtractor(extractor(first, birthday: 0.5, work: nil), recipeID: "first-recipe", for: handle)
        let firstRecipe = try #require(await kit.factExtractorRecipeIDs[handle])
        let store = try await kit.ensureKGStore(for: handle, now: now)
        let derivations = DerivationStore(storage: storage)
        let estateID = handle.estateUUID.uuidString.lowercased()
        let digest = GeniusLocusKit.factSourceDigest(Self.text)
        func fact(_ id: String, _ model: FactExtractorModelSpec, confidence: Double) -> KGFact {
            KGFact(id: id, subject: "Jack", predicate: "birthday", object: "June 20th", sourceDrawerID: source.id,
                addedBy: "distilled-fact-duty", evidenceQuote: Self.birthday, evidenceStart: 0,
                evidenceEnd: Self.birthday.unicodeScalars.count, evidenceStartUTF8Byte: 0,
                evidenceEndUTF8Byte: Self.birthday.utf8.count, sourceDigest: digest,
                extractorProviderID: model.providerID, extractorModelID: model.modelID,
                extractorModelVersion: model.modelVersion, extractionSchemaVersion: model.schemaVersion,
                operationalBitmap: GeniusLocusKit.factOperationalBitmap(kind: model.extractorKind,
                    assertion: .asserted, confidence: confidence), filedAt: now)
        }
        #expect(try await FactDerivationAdapter.publish(estateID: estateID, source: source, recipeID: firstRecipe,
            spec: first, facts: [fact("first-recipe-id", first, confidence: 0.5)], store: store,
            derivations: derivations, now: now) == 1)

        let second = spec("second")
        _ = try await kit.activateFactExtractor(extractor(second, birthday: 0.97, work: nil), recipeID: "second-recipe", for: handle)
        let secondRecipe = try #require(await kit.factExtractorRecipeIDs[handle])
        // The second recipe mints its own id; the stored id wins.
        #expect(try await FactDerivationAdapter.publish(estateID: estateID, source: source, recipeID: secondRecipe,
            spec: second, facts: [fact("second-recipe-id", second, confidence: 0.97)], store: store,
            derivations: derivations, now: now.addingTimeInterval(10)) == 0)
        let work = FactDerivationAdapter.workKey(estateID: estateID, source: source)
        let selected = try #require(try await derivations.accepted(workKey: work))
        #expect(selected.providerRecipeID == secondRecipe)
        let refreshed = try await rows(storage, sourceID: source.id)
        #expect(refreshed.map { text($0, "id") } == ["first-recipe-id"])
        #expect(try await refreshEvents(kit, handle, factID: "first-recipe-id").count == 1)

        // The same recipe again: the same inherited id, so the same artifact,
        // so a replay: retained, no write, no audit entry.
        #expect(try await FactDerivationAdapter.publish(estateID: estateID, source: source, recipeID: secondRecipe,
            spec: second, facts: [fact("second-recipe-id", second, confidence: 0.97)], store: store,
            derivations: derivations, now: now.addingTimeInterval(20)) == 0)
        #expect(try await derivations.accepted(workKey: work)?.resultID == selected.resultID)
        #expect(try await rows(storage, sourceID: source.id).map(\.values) == refreshed.map(\.values))
        #expect(try await refreshEvents(kit, handle, factID: "first-recipe-id").count == 1)
    }

    @Test("a transferred fact's refresh-written fields are checked against the source and the result's package")
    func transferredFactFieldsAreChecked() throws {
        let text = "é Ada lives in Paris.", quote = "Ada lives in Paris"
        let startByte = Array(text.utf8).count - Array("Ada lives in Paris.".utf8).count
        let revision = SourceRevision(estateID: "estate", sourceID: "source",
            contentDigest: DerivationIdentity.contentDigest(text), contextRevision: "content-kind:0")
        let source = DerivationSourceSnapshot(revision: revision, text: text)
        let result = try DerivationResult(workKey: WorkKey(sourceRevision: revision, taskID: "fact-extraction",
            semanticRecipeID: "recipe", catalogID: "catalog", targetPolicyRevision: "policy"), producerDeviceID: "local",
            packageID: "model@1", providerRecipeID: "recipe", qualityProfileID: "profile", outcome: .completeWithResults,
            coverage: DerivationCoverage(requestedShapeIDs: [], coveredRangesByShape: [:], complete: true),
            artifactRefs: [], createdAt: 0)
        func fact(start: Int = 2, end: Int = 2 + quote.unicodeScalars.count, schema: String = "v1",
                  model: String = "model", version: String = "1") -> KGFact {
            KGFact(id: "fact", subject: "Ada", predicate: "lives_in", object: "Paris", sourceDrawerID: "source",
                evidenceQuote: quote, evidenceStart: start, evidenceEnd: end, evidenceStartUTF8Byte: startByte,
                evidenceEndUTF8Byte: startByte + quote.utf8.count, sourceDigest: revision.contentDigest,
                extractorModelID: model, extractorModelVersion: version, extractionSchemaVersion: schema, filedAt: now)
        }
        #expect(GeniusLocusKit.validEvidence(fact(), source: source, result: result))
        for hostile in [fact(start: 0), fact(end: 99), fact(schema: ""), fact(model: "other"), fact(version: "2")] {
            #expect(!GeniusLocusKit.validEvidence(hostile, source: source, result: result))
        }
    }

    @Test("inheritance takes only rows bound to the publication's work key")
    func inheritanceIsScopedToTheWorkKey() async throws {
        let (kit, handle, storage) = try await openEstate("refresh-work-key")
        let source = try await capture(kit, handle)
        try await pass(kit, handle, model: "first", recipe: "first-recipe", birthday: 0.5, work: nil, at: 0)
        let stored = text(try row(try await rows(storage, sourceID: source.id), subject: "Jack"), "id")
        let candidate = KGFact(id: "minted", subject: "Jack", predicate: "birthday", object: "June 20th", sourceDrawerID: source.id,
            evidenceQuote: Self.birthday, sourceDigest: GeniusLocusKit.factSourceDigest(Self.text), extractionSchemaVersion: "v2", filedAt: now)
        let store = try await kit.ensureKGStore(for: handle, now: now)
        let estateID = handle.estateUUID.uuidString.lowercased()
        let work = try FactDerivationAdapter.workKey(estateID: estateID, source: source).digest()
        let typed = try FactDerivationAdapter.typedWorkKey(estateID: estateID, source: source).digest()
        #expect(try await store.inheritStoredFactIdentities([candidate], sourceID: source.id, workKeyDigest: work).map(\.id) == [stored])
        #expect(try await store.inheritStoredFactIdentities([candidate], sourceID: source.id, workKeyDigest: typed).map(\.id) == ["minted"])
    }
}
