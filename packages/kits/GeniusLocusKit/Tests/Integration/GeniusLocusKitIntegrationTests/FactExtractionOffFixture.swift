import FactExtractionKit
import Foundation
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import LatticeLib
import LocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations
import PersistenceKitInMemory
@testable import GeniusLocusKit

let factOffNow = Date(timeIntervalSince1970: 1_700_000_000)

actor FactOffCalls {
    private(set) var count = 0
    func record() { count += 1 }
}

struct FactOffExtractor: FactExtractor {
    let calls: FactOffCalls
    let spec = FactExtractorModelSpec(providerID: "fact-off", modelID: "fact-off", modelVersion: "1",
        schemaVersion: "kgfact-extraction-v1", extractorKind: .specializedModel,
        maximumInputCharacters: 16_384, maximumFactsPerSource: 8)
    func extract(_ request: FactExtractionRequest) async throws -> FactExtractionResponse {
        await calls.record()
        return FactExtractionResponse(sourceDigest: request.sourceDigest, providerID: spec.providerID,
            modelID: spec.modelID, modelVersion: spec.modelVersion, schemaVersion: spec.schemaVersion, candidates: [])
    }
}

struct FactOffScorer: LatticeScorer {
    let packageID = "fact-off-classifier", providerRecipeID = "fact-off-recipe", policyProfileID = "test"
    let supportedLanguages: Set<String> = ["en"]
    let labelLimit = 14, inputLimit = 4096
    func score(request: LatticeScoreRequest) async throws -> LatticeScoreResult {
        LatticeScoreResult.validate(request: request, packageID: packageID, providerRecipeID: providerRecipeID,
            policyProfileID: policyProfileID, scores: [.init(code: "600", rawScore: 0.91, scoreKind: .sigmoid)],
            coveredLabelIDs: request.catalog.labels.map(\.labelID), inputTruncated: false)
    }
}

func factOffEstate(migrated: Bool) async throws -> (GeniusLocusKit, EstateHandle) {
    let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
    let owner = OwnerCredentials(ownerIdentifier: "fact-off")
    let token = try await newEstateDatabase(storage)
    _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: factOffNow)
    if migrated { try await EstateFormatStore(storage: storage).stamp(.v1_7, now: factOffNow) }
    let kit = GeniusLocusKit()
    let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: factOffNow)
    if migrated {
        _ = try await GLKMigrationCatalog.upgrade(kit: kit, handle: handle, admission: mintSchemaUpgradeAdmission(), queue: makeInMemoryQueue(), now: factOffNow)
    } else {
        _ = try await GLKMigrationCatalog.createCurrentLayout(kit: kit, handle: handle, newDatabase: token, now: factOffNow)
    }
    return (kit, handle)
}

func factOffCapture(_ kit: GeniusLocusKit, _ handle: EstateHandle,
                    content: String = "A circuit analysis note.") async throws -> Drawer {
    try await kit.capture(handle, CaptureFrame(content: content, channel: .typed, room: "fact-off",
        latticeAnchor: LatticeAnchor(udcCode: "500"), addedBy: "test", embeddingModelID: "test-v1",
        eventTime: factOffNow), now: factOffNow)
}

func activateFactOffScorer(_ kit: GeniusLocusKit, _ handle: EstateHandle) async throws {
    let catalog = LatticeLabelCatalog(catalogID: "fact-off-catalog", latticeDigest: String(repeating: "a", count: 64),
        language: "en", depth: 1, labels: [.init(code: "600", labelID: "fdc:600", descriptiveText: "Technology",
            hierarchyPath: ["000", "600"])])
    let policy = LatticeScorePolicy(catalogID: catalog.catalogID, policyRevision: "v1",
        qualityRanks: ["test": 1], minimumScoreByProfile: ["test": 0.85])
    try await kit.activateLatticeScorer(.init(scorer: FactOffScorer(), catalog: catalog, policy: policy), for: handle)
}
