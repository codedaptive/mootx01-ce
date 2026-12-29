#if GLK_MIGRATION_V1_6_TO_V1_7

import CorpusKit
import EngramLib
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
@testable import SynapseKit
import Testing
@testable import GeniusLocusKitSchemaMigrations

@testable import GeniusLocusKit

// Shared setup for the WholeRecordFloatVacuumMigrationTests suite: the owner, instant, model and probe,
// the fixture rows, the row and claim counters, the ordered-id reader and the estate maker.

let testOwner = OwnerCredentials(ownerIdentifier: "test-owner-mig17")
let testNow = Date(timeIntervalSince1970: 1_756_000_000)
let model = "corpus-deterministic-v1"
let version = "1.0.0"
let probe = Engram(blocks: 0x0F0F_0F0F_0F0F_0F0F, 0x0F0F_0F0F_0F0F_0F0F,
                           0x0F0F_0F0F_0F0F_0F0F, 0x0F0F_0F0F_0F0F_0F0F)

func binaryPayload(_ fill: UInt8) -> VectorPayload {
    VectorPayload(kind: .binary, dim: 256, bytes: [UInt8](repeating: fill, count: 32))
}

func span(_ index: UInt32, _ int8: [Int8]) -> SpanVectorInput {
    SpanVectorInput(index: index, int8: int8, scale: 1, startWord: 0, endWord: 3, contentVersion: "cv")
}

/// Write the fixture rows through the store's own writers: two binary rows
/// (kind 0, lane 0), two float rows (kind 1, lane 1), two span rows (kind 2)
/// under the Arctic model id, one raw hnsw_graph row, and the CorpusKit
/// claims on lanes 0 and 1.
func seedRows(_ storage: any Storage) async throws {
    try await storage.migrate(to: VectorStore.schemaDeclaration)
    try await storage.migrate(to: VectorRepresentationClaims.schemaDeclaration)
    let store = VectorStore(storage: storage)
    try await store.addPayload(itemID: "i1", vectorIndex: 0, payload: binaryPayload(0x0F),
                               modelID: model, modelVersion: version, filedAt: testNow)
    try await store.addPayload(itemID: "i2", vectorIndex: 0, payload: binaryPayload(0xF0),
                               modelID: model, modelVersion: version, filedAt: testNow)
    try await store.addPayload(itemID: "i1", vectorIndex: 1, payload: VectorPayload(floats: [1, 0]),
                               modelID: model, modelVersion: version, filedAt: testNow)
    try await store.addPayload(itemID: "i2", vectorIndex: 1, payload: VectorPayload(floats: [0, 1]),
                               modelID: model, modelVersion: version, filedAt: testNow)
    try await store.writeSpanVectors(itemID: "i1", modelID: "arctic-embed-s-w60", modelVersion: "1",
                                     spans: [span(0, [1, 2]), span(1, [3, 4])], filedAt: testNow)
    try await store.flush()
    _ = try await storage.rowStore.insert(table: "hnsw_graph", values: [
        "model_id": .text(model), "node_idx": .int(0), "node_id": .text("i1"),
        "layer": .int(0), "neighbours": .blob(Data([1, 0, 0, 0])), "generation": .int(0),
    ])
    let claims = VectorRepresentationClaims(storage: storage)
    for lane in [0, 1] {
        try await claims.registerClaim(
            consumer: CorpusContentEngine.claimsConsumer,
            key: VectorRepresentationKey(modelID: model, modelVersion: version, vectorIndex: lane),
            now: testNow)
    }
}

func kindCount(_ storage: any Storage, _ kind: Int64) async throws -> Int {
    try await storage.rowStore.count(
        table: "vectors", where: .eq(Column(table: "vectors", name: "kind"), .int(kind)))
}

func graphCount(_ storage: any Storage) async throws -> Int {
    try await storage.rowStore.count(table: "hnsw_graph", where: nil)
}

func claimLanes(_ storage: any Storage) async throws -> [Int] {
    try await VectorRepresentationClaims(storage: storage)
        .claims(consumer: CorpusContentEngine.claimsConsumer)
        .map(\.vectorIndex)
}

func orderedIDs(_ storage: any Storage, sidecarURL: URL? = nil) async throws -> [String] {
    let store = VectorStore(storage: storage, sidecarURL: sidecarURL)
    return try await store.findNearest(probe: probe, modelID: model, limit: 10).map(\.itemID)
}

/// An estate on `storage` stamped at `stamp` (or unstamped when nil) carrying
/// the fixture rows.
func makeEstate(
    storage: any Storage,
    stampedAt stamp: EstateFormatVersion?
) async throws -> (kit: GeniusLocusKit, handle: EstateHandle) {
    _ = try await LocusKit.Estate.create(storage: storage, owner: testOwner, now: testNow)
    try await seedRows(storage)
    if let stamp {
        try await EstateFormatStore(storage: storage).stamp(stamp, now: testNow)
    }
    let kit = GeniusLocusKit()
    let handle = try await kit.open(
        storage: storage, owner: testOwner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: testNow)
    return (kit, handle)
}

func inMemory() -> InMemoryStorage {
    InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
}

#endif // GLK_MIGRATION_V1_6_TO_V1_7
