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

@Suite("P03 accepted fact publication", .serialized)
struct P03FactPublicationTests {
    let now = Date(timeIntervalSince1970: 1_700_000_000)

    func openEstate(_ owner: String) async throws -> (GeniusLocusKit, EstateHandle, InMemoryStorage) {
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

    func spec(_ modelID: String = "p03-publication-v1") -> FactExtractorModelSpec {
        FactExtractorModelSpec(providerID: "p03-test-provider", modelID: modelID,
            modelVersion: "1", schemaVersion: "kgfact-extraction-v1",
            extractorKind: .specializedModel, maximumInputCharacters: 16_384,
            maximumFactsPerSource: 8)
    }

    func capture(_ kit: GeniusLocusKit, _ handle: EstateHandle, _ content: String) async throws -> Drawer {
        try await kit.capture(handle, CaptureFrame(content: content, channel: .typed, room: "p03-publication",
            latticeAnchor: LatticeAnchor(udcCode: "000"), addedBy: "p03-test", embeddingModelID: "test-v1",
            eventTime: now), now: now)
    }
}
