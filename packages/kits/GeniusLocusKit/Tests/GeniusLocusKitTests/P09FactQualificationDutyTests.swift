import FactExtractionKit
import Foundation
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
@_spi(Testing) @testable import GeniusLocusKit

@Suite("P09 qualification consumed by the real fact duty", .serialized)
struct P09FactQualificationDutyTests {
    private let now = Date(timeIntervalSince1970: 1_700_000_000)
    private let source = "Zoë's birthday is June 20. Zoë works at Acme."

    private func open() async throws -> (GeniusLocusKit, EstateHandle, InMemoryStorage) {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let credentials = OwnerCredentials(ownerIdentifier: "p09-duty")
        let newDatabase = try await newEstateDatabase(storage)
        _ = try await LocusKit.Estate.create(storage: storage, owner: credentials, now: now)
        let handle = try await kit.open(storage: storage, owner: credentials,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        _ = try await GLKMigrationCatalog.createCurrentLayout(kit: kit, handle: handle, newDatabase: newDatabase, now: now)
        try await kit.permitFactExtractionForTesting(for: handle, now: now)
        return (kit, handle, storage)
    }
    private func capture(_ kit: GeniusLocusKit, _ handle: EstateHandle) async throws -> Drawer {
        try await kit.capture(handle, CaptureFrame(content: source, channel: .typed, room: "facts",
            latticeAnchor: LatticeAnchor(udcCode: "000"), addedBy: "test",
            embeddingModelID: "test-v1", eventTime: now), now: now)
    }
    private func policy(_ mode: FactQualificationMode) -> FactQualificationPolicy {
        FactQualificationPolicy(mode: mode, profileID: "p09-contract-only-en-v1",
            qualifiedForFiltering: true, languages: ["en"], positiveThreshold: 0.8, negativeThreshold: 0.2)
    }

    @Test("shadow, positive routing and provider-error fallback reach the existing extraction duty")
    func consumedRequests() async throws {
        for scenario in ["shadow", "positive", "failure"] {
            let (kit, handle, _) = try await open()
            let drawer = try await capture(kit, handle)
            let qualifier = P09DutyQualifier(scenario: scenario)
            let extractor = P09DutyExtractor()
            _ = try await kit.activateFactExtractor(extractor, recipeID: "p09-canonical-test-v1", for: handle)
            try await kit.activateFactQualifier(qualifier, policy: policy(scenario == "shadow" ? .shadow : .filter), languageHint: "en", for: handle)
            let report = try await kit.runFactExtractionBatch(handle, now: now)
            #expect(report.factsFiled == 1)
            #expect(report.failedSources == 0 && report.candidatesRejected == 0)
            let seen = await qualifier.requests
            #expect(seen.count == 1)
            #expect(seen.first?.source.request.sourceID == drawer.id)
            #expect(seen.first?.source.request.sourceText == source)
            let calls = await extractor.shapedRequests
            #expect(calls.count == 1)
            #expect(await extractor.legacyCalls == 0)
            let expected = scenario == "positive" ? ["birthday"] : FactShapeCatalog.shapes.map(\.id)
            #expect(calls.first?.shapeIDs == expected)
            let estate = try await kit.estate(for: handle)
            let facts = try await estate.allKGFacts()
            #expect(facts.count == 1 && facts.first?.sourceDrawerID == drawer.id)
            #expect(facts.first?.evidenceQuote == "Zoë's birthday is June 20.")
        }
    }

    @Test("positive routing files and cites an accepted chunk qualification for exactly the unrouted shapes")
    func positiveExclusionsAreAcceptedChunkQualifications() async throws {
        let (kit, handle, storage) = try await open()
        let drawer = try await capture(kit, handle)
        let qualifier = P09DutyQualifier(scenario: "positive")
        _ = try await kit.activateFactExtractor(P09DutyExtractor(), recipeID: "p09-canonical-test-v1", for: handle)
        try await kit.activateFactQualifier(qualifier, policy: policy(.filter), languageHint: "en", for: handle)
        let report = try await kit.runFactExtractionBatch(handle, now: now)
        #expect(report.factsFiled == 1)
        let rows = try await storage.rowStore.query(table: "derivation_results", where: .and([
            .eq(Column(table: "derivation_results", name: "source_id"), .text(drawer.id)),
            .eq(Column(table: "derivation_results", name: "task_id"), .text("fact-qualification")),
        ]), orderBy: [], limit: 8, offset: nil)
        let receipts = try rows.map { row -> DerivationResult in
            guard case .blob(let bytes)? = row["envelope"] else { throw P09DutyError.missingEnvelope }
            return try JSONDecoder().decode(DerivationResult.self, from: bytes)
        }
        #expect(receipts.count == 1)
        let receipt = try #require(receipts.first)
        let unrouted = FactShapeCatalog.shapes.map(\.id).filter { $0 != "birthday" }.sorted()
        let scope = SourceByteRange(start: 0, end: source.utf8.count)
        #expect(receipt.outcome == .filteredNegative && receipt.artifactRefs.isEmpty)
        #expect(receipt.coverage.requestedShapeIDs == unrouted)
        #expect(receipt.coverage.reason == "qualification-scope-v1:0:\(source.utf8.count)")
        #expect(receipt.coverage.qualificationScope(sourceUTF8ByteCount: source.utf8.count) == scope)
        let base = FactQualificationDerivation.workKey(revision: receipt.workKey.sourceRevision,
            qualifier: qualifier, policy: policy(.filter), languageHint: "en")
        let scoped = FactQualificationDerivation.scopedWorkKey(base, shapes: unrouted, scope: scope)
        #expect(receipt.workKey == scoped)
        let derivations = DerivationStore(storage: storage)
        #expect(try await derivations.accepted(workKey: scoped)?.resultID == receipt.resultID)
        let digest = try scoped.digest()
        let cited = TypedFactProgress(qualifiedExcludedShapes: [digest: unrouted],
            qualifiedExclusionRanges: [digest: [scope]])
        #expect(try await FactQualificationDerivation.checkpointExclusionsCurrent(base: base, typed: cited,
            derivations: derivations))
        // A key with no recorded range, a range that is not the receipt's, or
        // another qualifier policy is not current.
        let unranged = TypedFactProgress(qualifiedExcludedShapes: [digest: unrouted])
        #expect(try await !FactQualificationDerivation.checkpointExclusionsCurrent(base: base, typed: unranged,
            derivations: derivations))
        let moved = TypedFactProgress(qualifiedExcludedShapes: [digest: unrouted],
            qualifiedExclusionRanges: [digest: [SourceByteRange(start: 0, end: 10)]])
        #expect(try await !FactQualificationDerivation.checkpointExclusionsCurrent(base: base, typed: moved,
            derivations: derivations))
        let otherBase = FactQualificationDerivation.workKey(revision: receipt.workKey.sourceRevision,
            qualifier: qualifier, policy: policy(.filter), languageHint: "de")
        #expect(try await !FactQualificationDerivation.checkpointExclusionsCurrent(base: otherBase, typed: cited,
            derivations: derivations))
        #expect(cited.coverage.reason.flatMap { ExclusionReason.parse($0)?.parts.0.first?.scope } == [scope])
    }

    @Test("a whole-source negative from a result that is not ready files nothing")
    func notReadyNegativeStagesNothing() async throws {
        let (kit, handle, storage) = try await open()
        let drawer = try await capture(kit, handle)
        let qualifier = P09DutyQualifier(scenario: "negative")
        let notReady = FactQualificationResult(inputIdentity: "", packageID: qualifier.packageID,
            providerRecipeID: qualifier.providerRecipeID, catalogID: FactShapeCatalog.catalogID,
            catalogVersion: FactShapeCatalog.version, catalogDigest: FactShapeCatalog.digest,
            scores: [], coveredSpans: [], truncated: false)
        await #expect(throws: DerivationStoreError.self) {
            _ = try await FactQualificationDerivation.publishNegative(estateID: "p09", source: drawer,
                qualifier: qualifier, policy: policy(.filter), result: notReady, languageHint: "en",
                storage: storage, now: now)
        }
        let rows = try await storage.rowStore.query(table: "derivation_results",
            where: .eq(Column(table: "derivation_results", name: "source_id"), .text(drawer.id)),
            orderBy: [], limit: 8, offset: nil)
        #expect(rows.isEmpty)
    }

    @Test("accepted full negative settles qualification without extraction, empty success or rejection")
    func negativeIsItsOwnAcceptedResult() async throws {
        let (kit, handle, storage) = try await open()
        let drawer = try await capture(kit, handle)
        let qualifier = P09DutyQualifier(scenario: "negative")
        let extractor = P09DutyExtractor()
        _ = try await kit.activateFactExtractor(extractor, recipeID: "p09-canonical-test-v1", for: handle)
        try await kit.activateFactQualifier(qualifier, policy: policy(.filter), languageHint: "en", for: handle)
        let report = try await kit.runFactExtractionBatch(handle, now: now)
        #expect(report.factsFiled == 0 && report.completedSources == 0)
        #expect(report.failedSources == 0 && report.candidatesRejected == 0)
        #expect(await qualifier.requests.count == 1)
        #expect(await extractor.shapedRequests.isEmpty)
        #expect(await extractor.legacyCalls == 0)
        let rows = try await storage.rowStore.query(table: "derivation_results", where: .and([
            .eq(Column(table: "derivation_results", name: "source_id"), .text(drawer.id)),
            .eq(Column(table: "derivation_results", name: "task_id"), .text("fact-qualification")),
        ]), orderBy: [], limit: 8, offset: nil)
        let results = try rows.map { row -> DerivationResult in
            guard case .blob(let bytes)? = row["envelope"] else { throw P09DutyError.missingEnvelope }
            return try JSONDecoder().decode(DerivationResult.self, from: bytes)
        }
        #expect(results.count == 1)
        let result = try #require(results.first)
        #expect(result.outcome == .filteredNegative)
        #expect(result.artifactRefs.isEmpty)
        #expect(result.workKey.semanticRecipeID == "shape-classifier-v1")
        #expect(result.workKey.catalogID == FactShapeCatalog.catalogID)
        #expect(result.packageID == qualifier.packageID && result.providerRecipeID == qualifier.providerRecipeID)
        #expect(result.qualityProfileID == "p09-contract-only-en-v1")
        #expect(result.coverage.complete && result.coverage.omittedRanges.isEmpty)
        #expect(Set(result.coverage.requestedShapeIDs) == Set(FactShapeCatalog.shapes.map(\.id)))
        for shape in FactShapeCatalog.shapes {
            #expect(result.coverage.coveredRangesByShape[shape.id] == [SourceByteRange(start: 0, end: source.utf8.count)])
        }
        let accepted = try await DerivationStore(storage: storage).accepted(workKey: result.workKey)
        #expect(accepted?.resultID == result.resultID)
        let estate = try await kit.estate(for: handle)
        let refreshedRows = try await estate.getDrawers(ids: [drawer.id])
        let refreshed = try #require(refreshedRows.first)
        #expect(!refreshed.areFactsExtracted)
        #expect(refreshed.operationalBitmap & (Int64(1) << 29) == 0)
        #expect(try await estate.allKGFacts().isEmpty)
        _ = try await kit.runFactExtractionBatch(handle, now: now.addingTimeInterval(1))
        #expect(await qualifier.requests.count == 1)
        #expect(await extractor.shapedRequests.isEmpty)
        #expect(await extractor.legacyCalls == 0)
    }
}

private enum P09DutyError: Error { case missingEnvelope }
private actor P09DutyQualifier: FactQualifier {
    nonisolated let packageID = String(repeating: "a", count: 64)
    nonisolated let providerRecipeID = "p09-test-classifier-v1"
    nonisolated let taskRecipeID = "fact-qualification-shapes-v1"
    let scenario: String
    private(set) var requests: [FactQualificationRequest] = []
    init(scenario: String) { self.scenario = scenario }
    func qualify(_ request: FactQualificationRequest) async throws -> FactQualificationResult {
        requests.append(request)
        if scenario == "failure" { throw FactExtractionError.inferenceFailed("fixture") }
        let scores = request.labels.map { label in
            FactQualificationScore(shapeID: label.id, score: scenario == "positive" && label.id == "birthday" ? 0.95 : 0.05)
        }
        return FactQualificationResult(inputIdentity: request.inputIdentity, packageID: packageID,
            providerRecipeID: providerRecipeID, catalogID: FactShapeCatalog.catalogID,
            catalogVersion: FactShapeCatalog.version, catalogDigest: FactShapeCatalog.digest,
            scores: scores, coveredSpans: request.source.request.eligibleSourceSpans, truncated: false)
    }
}
private actor P09DutyExtractor: FactExtractor, ShapedFactExtractor {
    nonisolated let spec = FactExtractorModelSpec(providerID: "p09-test", modelID: "p09-shaped-test",
        modelVersion: "1", schemaVersion: "canonical-facts-v1", extractorKind: .specializedModel,
        maximumInputCharacters: 12_000, maximumFactsPerSource: 8)
    private(set) var legacyCalls = 0
    private(set) var shapedRequests: [ShapedFactRequest] = []
    nonisolated func shapeCapabilities() -> [FactShapeCapability] {
        [.init(shapeIDs: FactShapeCatalog.shapes.map(\.id), languages: ["en"], textOnly: true,
            maximumInputTokens: 1024, supportedAssertionKinds: [.asserted], templateAdapterID: "p09-test")]
    }
    private func response(_ request: FactExtractionRequest) -> FactExtractionResponse {
        FactExtractionResponse(sourceDigest: request.sourceDigest, providerID: spec.providerID,
            modelID: spec.modelID, modelVersion: spec.modelVersion, schemaVersion: spec.schemaVersion,
            candidates: [FactCandidate(subject: "Zoë", predicate: "birthday_on", object: "June 20",
                evidenceQuote: "Zoë's birthday is June 20.", confidence: 0.95)])
    }
    func extract(_ request: FactExtractionRequest) async throws -> FactExtractionResponse {
        legacyCalls += 1
        return response(request)
    }
    func extractShaped(_ request: ShapedFactRequest) async throws -> ShapedFactResult {
        shapedRequests.append(request)
        let response = response(request.request)
        let value = CanonicalFactValue(shapeID: "birthday", predicateID: "birthday_on", valueType: .date,
            normalizedValue: "--06-20", temporalPrecision: .monthDay, assertionKind: .asserted,
            polarity: .positive, modality: .factual, attribution: "user")
        return ShapedFactResult(response: response,
            canonicalCandidates: [.init(candidate: response.candidates[0], canonicalValue: value)],
            coverage: .init(requestedShapeIDs: request.shapeIDs,
                coveredSpansByShape: Dictionary(uniqueKeysWithValues: request.shapeIDs.map { ($0, request.request.eligibleSourceSpans) }),
                complete: true), rejectedReasons: [], outcome: .completeWithResults)
    }
}
