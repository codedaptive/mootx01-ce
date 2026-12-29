import Foundation
import CorpusKit
import CorpusKitProviders
import FactExtractionKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import Testing
@testable import GeniusLocusKit

struct P03IdentityFixture: Decodable {
    struct WorkFields: Decodable {
        let taskId: String; let semanticRecipeId: String; let catalogId: String; let targetPolicyRevision: String
    }
    let sourceText: String; let sourceByteCount: Int; let sourceRevision: SourceRevision
    let workFields: WorkFields
    let sourceCanonicalJSON: String; let sourceDigest: String
    let workCanonicalJSON: String; let workDigest: String
    var work: WorkKey {
        WorkKey(sourceRevision: sourceRevision, taskID: workFields.taskId, semanticRecipeID: workFields.semanticRecipeId,
                catalogID: workFields.catalogId, targetPolicyRevision: workFields.targetPolicyRevision)
    }
}

struct P03Fixture: Decodable {
    struct CoverageCase: Decodable {
        let name: String; let covered: [String: [[Int]]]; let omitted: [[Int]]; let complete: Bool; let valid: Bool
    }
    struct Artifact: Decodable { let artifactId: String; let kind: String; let text: String; let digest: String; let byteCount: Int }
    struct ResultGolden: Decodable {
        let canonicalJSON: String; let digest: String; let id: String; let createdAt: Int64
        let producerDeviceId: String; let packageId: String; let providerRecipeId: String; let qualityProfileId: String
    }
    let unicodeIdentity: P03IdentityFixture
    let requestedShapeIds: [String]; let coverageCases: [CoverageCase]; let outcomes: [String]
    let artifact: Artifact; let resultGolden: ResultGolden
    static func load() throws -> (P03IdentityFixture, Self) {
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
            .appendingPathComponent("Fixtures/adr032033/P03-identity-acceptance.json")
        let bytes = try Data(contentsOf: url)
        return (try JSONDecoder().decode(P03IdentityFixture.self, from: bytes), try JSONDecoder().decode(Self.self, from: bytes))
    }
}

@Suite("P03 derivation identity and deterministic local acceptance", .serialized)
struct DerivationIdentityAcceptanceTests {
    func whole(_ source: P03IdentityFixture, _ f: P03Fixture) -> DerivationCoverage {
        DerivationCoverage(requestedShapeIDs: f.requestedShapeIds,
            coveredRangesByShape: Dictionary(uniqueKeysWithValues: f.requestedShapeIds.map {
                ($0, [SourceByteRange(start: 0, end: source.sourceByteCount)])
            }), complete: true)
    }
    func policy(_ source: P03IdentityFixture) -> DerivationAcceptancePolicy {
        .init(taskID: source.workFields.taskId, semanticRecipeID: source.workFields.semanticRecipeId,
              catalogID: source.workFields.catalogId, targetPolicyRevision: source.workFields.targetPolicyRevision,
              qualityRanks: ["small-qualified": 1, "large-qualified": 2])
    }
    func result(_ source: P03IdentityFixture, _ f: P03Fixture,
                        outcome: DerivationOutcome = .completeWithResults,
                        coverage: DerivationCoverage? = nil, refs: [DerivationArtifactRef]? = nil,
                        quality: String = "small-qualified", createdAt: Int64? = nil) throws -> DerivationResult {
        let a = f.artifact; let g = f.resultGolden
        return try DerivationResult(workKey: source.work, producerDeviceID: g.producerDeviceId,
            packageID: g.packageId, providerRecipeID: g.providerRecipeId, qualityProfileID: quality,
            outcome: outcome, coverage: coverage ?? whole(source, f),
            artifactRefs: refs ?? [.init(artifactID: a.artifactId, kind: a.kind, digest: a.digest, byteCount: a.byteCount)],
            createdAt: createdAt ?? g.createdAt)
    }
    func fixtureValidator(_ f: P03Fixture) -> DerivationArtifactValidator {
        let expected = Data(f.artifact.text.utf8)
        let artifactID = f.artifact.artifactId
        return { result, artifacts, _ in
            result.artifactRefs.allSatisfy { $0.kind == "fixture.payload.v1" } &&
                artifacts == [artifactID: expected]
        }
    }
    func backing() async throws -> InMemoryStorage {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await storage.open(schema: DerivationStore.schemaDeclaration)
        return storage
    }
    func commit(_ preparation: DerivationPreparation, source: DerivationSourceSnapshot,
                        storage: any Storage) async throws -> DerivationDisposition {
        let prepared = try #require(preparation.prepared)
        return try await storage.transaction(isolation: .serializable) { transaction in
            try await DerivationStore.commit(prepared, currentSource: source, rowStore: transaction.rowStore)
        }
    }
}
