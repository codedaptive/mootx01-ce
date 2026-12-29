import FactExtractionKit
import Foundation
@_spi(Testing) import GeniusLocusKit
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing

struct ReceiverGateRefusalFixture {
    static let now = Date(timeIntervalSince1970: 1_700_000_000)
    static let text = "Jacke's birthday is June 20th."
    let producer: GeniusLocusKit
    let producerHandle: EstateHandle
    let receiver: GeniusLocusKit
    let receiverHandle: EstateHandle
    let storage: InMemoryStorage
    let gate: DerivationResultsWriteFailingStorage
    let original: DerivationResult
    let refreshed: DerivationResult
    let empty: DerivationResult
    let policies: DerivationReceiverPolicies

    static func open(_ storage: any Storage, estateID: UUID) async throws -> (GeniusLocusKit, EstateHandle) {
        let owner = OwnerCredentials(ownerIdentifier: "gate-refusal")
        let kit = GeniusLocusKit()
        let params = EstateProvisionParams(estateName: "GateRefusal", kind: .glk, zoomWindowLow: 1,
            zoomWindowHigh: 10, frameworkProfile: "KnowledgeWork", syncMode: .none, lifetime: .ephemeral)
        let provisioned = try await kit.provision(newDatabase: try await newEstateDatabase(storage), storage: storage,
            owner: owner, params: params, now: now)
        try await kit.close(provisioned)
        try await DrawerStore(storage: storage, now: now).setMeta(key: "estate_uuid", value: estateID.uuidString.lowercased())
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        try await kit.permitFactExtractionForTesting(for: handle, now: now)
        return (kit, handle)
    }

    struct Extractor: FactExtractor {
        let spec: FactExtractorModelSpec
        let confidence: Double

        init(_ model: String, confidence: Double) {
            self.spec = FactExtractorModelSpec(providerID: "gate-test", modelID: model, modelVersion: "1",
                schemaVersion: "kgfact-extraction-v1", extractorKind: .specializedModel,
                maximumInputCharacters: 16_384, maximumFactsPerSource: 8)
            self.confidence = confidence
        }

        func extract(_ request: FactExtractionRequest) async throws -> FactExtractionResponse {
            FactExtractionResponse(sourceDigest: request.sourceDigest, providerID: spec.providerID,
                modelID: spec.modelID, modelVersion: spec.modelVersion, schemaVersion: spec.schemaVersion,
                candidates: [FactCandidate(subject: "Jacke", predicate: "birthday", object: "June 20th",
                    evidenceQuote: ReceiverGateRefusalFixture.text, confidence: confidence)])
        }
    }

    static func copy(_ table: String, from: InMemoryStorage, to: InMemoryStorage,
                     where predicate: StoragePredicate? = nil) async throws {
        let rows = try await from.rowStore.query(table: table, where: predicate, orderBy: [], limit: nil, offset: nil)
        for row in rows {
            _ = try await to.rowStore.upsert(table: table, values: row.values,
                conflictColumns: [table == "kg_fact_canonical_values" ? "fact_id" : "id"])
        }
    }

    static func make() async throws -> Self {
        let estateID = UUID()
        let a = InMemoryStorage(configuration: .init(estateID: estateID, backend: .inMemory))
        let b = InMemoryStorage(configuration: .init(estateID: estateID, backend: .inMemory))
        let (producer, ah) = try await open(a, estateID: estateID)
        let gate = DerivationResultsWriteFailingStorage(b)
        let (receiver, bh) = try await open(gate, estateID: estateID)
        let source = try await producer.capture(ah, CaptureFrame(content: text, channel: .typed, room: "gate",
            latticeAnchor: LatticeAnchor(udcCode: "000"), addedBy: "test", embeddingModelID: "test-v1", eventTime: now), now: now)
        _ = try await producer.activateFactExtractor(Extractor("first", confidence: 0.9), recipeID: "first", for: ah)
        try #require(try await producer.runFactExtractionBatch(ah, now: now).completedSources == 1)
        let original = try #require(try await producer.acceptedFactDerivation(ah, sourceID: source.id))
        for table in ["nodes", "drawers", "derivation_results", "derivation_result_parts", "kg_facts",
                      "fact_derivation_bindings", "kg_fact_canonical_values"] {
            try await copy(table, from: a, to: b)
        }
        let work = original.workKey
        let initialPolicy = DerivationAcceptancePolicy(taskID: work.taskID, semanticRecipeID: work.semanticRecipeID,
            catalogID: work.catalogID, targetPolicyRevision: work.targetPolicyRevision, qualityRanks: [original.qualityProfileID: 1])
        try #require(try await receiver.acceptTransferredDerivation(bh, resultID: original.resultID,
            policies: .init(accepted: [initialPolicy]), now: now) == .accepted)
        let fact = try #require(try await b.rowStore.query(table: "kg_facts",
            where: .eq(Column(table: "kg_facts", name: "sourceDrawerID"), .text(source.id)),
            orderBy: [], limit: 1, offset: nil).first)
        guard case let .text(factID)? = fact["id"] else { throw FixtureError.missingBitmap }
        _ = try await producer.activateFactExtractor(Extractor("second", confidence: 0.65), recipeID: "second", for: ah)
        try #require(try await producer.runFactExtractionBatch(ah, now: now.addingTimeInterval(10)).completedSources == 1)
        let refreshed = try #require(try await producer.acceptedFactDerivation(ah, sourceID: source.id))
        try #require(refreshed.resultID != original.resultID)
        for (table, column) in [("derivation_results", "id"), ("derivation_result_parts", "result_id")] {
            try await copy(table, from: a, to: b, where: .eq(Column(table: table, name: column), .text(refreshed.resultID)))
        }
        let held = try #require(try await b.rowStore.query(table: "kg_facts",
            where: .eq(Column(table: "kg_facts", name: "id"), .text(factID)), orderBy: [], limit: 1, offset: nil).first)
        let bitmap: Int64
        switch held["adjectiveBitmap"] {
        case .bitmap(let value)?, .int(let value)?: bitmap = value
        default: throw FixtureError.missingBitmap
        }
        _ = try await b.rowStore.update(table: "kg_facts", values: ["adjectiveBitmap": .bitmap((bitmap & ~63) | 3)],
            where: .eq(Column(table: "kg_facts", name: "id"), .text(factID)))

        let second = try await receiver.capture(bh, CaptureFrame(content: "A friendly hello.", channel: .typed, room: "gate",
            latticeAnchor: LatticeAnchor(udcCode: "000"), addedBy: "test", embeddingModelID: "test-v1", eventTime: now), now: now)
        let secondWork = FactDerivationAdapter.workKey(estateID: estateID.uuidString.lowercased(), source: second)
        let shape = FactDerivationAdapter.shapeID
        var offset: Int64 = 0
        var empty: DerivationResult
        repeat {
            empty = try DerivationResult(workKey: secondWork, producerDeviceID: "peer", packageID: "model@1",
                providerRecipeID: "empty", qualityProfileID: "empty", outcome: .completeEmpty,
                coverage: .init(requestedShapeIDs: [shape], coveredRangesByShape: [shape: [
                    SourceByteRange(start: 0, end: second.content.utf8.count)]], complete: true),
                artifactRefs: [], createdAt: EpochMillis.from(now) + offset)
            offset += 1
        } while empty.resultID < refreshed.resultID
        try await DerivationStore(storage: b).stage(empty)
        let policies = DerivationReceiverPolicies(accepted: [
            .init(taskID: work.taskID, semanticRecipeID: work.semanticRecipeID, catalogID: work.catalogID,
                targetPolicyRevision: work.targetPolicyRevision,
                qualityRanks: [original.qualityProfileID: 1, refreshed.qualityProfileID: 2, "empty": 1]),
            .init(taskID: secondWork.taskID, semanticRecipeID: secondWork.semanticRecipeID, catalogID: secondWork.catalogID,
                targetPolicyRevision: secondWork.targetPolicyRevision, qualityRanks: ["empty": 1])])
        return .init(producer: producer, producerHandle: ah, receiver: receiver, receiverHandle: bh,
            storage: b, gate: gate, original: original, refreshed: refreshed, empty: empty, policies: policies)
    }

    enum FixtureError: Error { case missingBitmap }
}
