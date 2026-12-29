// Past 150 lines: the setup for CorpusSyncEngineStateTests's tests; one file keeps the helpers its tests share.

import ConvergenceKit
import ConvergenceKitFederation
import CorpusKitTestSupport
import EngramLib
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import SubstrateTypes
import SynapseKit
import Testing

import CorpusKit

extension CorpusSyncEngineStateTests {
    /// The refusal a test engine's enable throws.
    struct EnableRefused: Error {}

    /// A Federation engine whose public `enable` is refused before it changes
    /// anything. Every other call goes to a real `FederationSyncEngine`, so the only
    /// difference from a working engine is the refused enable.
    final class EnableRefusingEngine: SyncEngine, Sendable {
        private let inner = FederationSyncEngine()

        func enable(manifest: SyncManifest, storage: any Storage) async throws {
            throw EnableRefused()
        }

        func disable() async throws { try await inner.disable() }

        func push() async throws -> SyncReceipt { try await inner.push() }

        func pull() async throws -> SyncReceipt { try await inner.pull() }

        func subscribe() -> AsyncStream<SyncEvent> { inner.subscribe() }

        var state: SyncState {
            get async { await inner.state }
        }
    }

    /// The error `body` throws, or nil when it returns.
    func thrownError(_ body: () async throws -> Void) async -> (any Error)? {
        do {
            try await body()
            return nil
        } catch {
            return error
        }
    }

    /// The fixture's erasure key for ("source-S", 100, 0, 1)
    /// (`corpus_erasure_identity_vectors.json`, e1).
    static let e1ErasureKey = UUID(uuidString: "691659EF-2F6E-59C5-8109-AEECB39D7D2F")!

    /// A future-schema erasure record for S at schema version 3: what a peer on schema
    /// 3 pushes to a receiver still on version 2.
    func futureErasureRecord() -> SyncRecord {
        SyncRecord(
            table: CorpusErasureStore.tableName,
            event: .insert,
            rowKey: Self.e1ErasureKey,
            values: SyncValueMap([
                "id": .uuid(Self.e1ErasureKey),
                "source_id": .text(sourceS),
                "physical_time": .int(100),
                "logical_count": .int(0),
                "node_id": .int(1)
            ]),
            hlc: PackedHLC(HLC(physicalTime: 100, logicalCount: 0, nodeID: 1)),
            schemaVersion: 3,
            kitID: "CorpusKit")
    }

    /// The CorpusKit manifest at schema version 3, the version the sender speaks.
    func futureManifest() -> SyncManifest {
        SyncManifest(
            kitID: "CorpusKit",
            schemaVersion: 3,
            zoneIdentifier: "skew",
            tables: [
                SyncedTable(name: "chunks", primaryKeyColumn: "id", conflictPolicy: .appendOnly),
                SyncedTable(name: CorpusErasureStore.tableName, primaryKeyColumn: "id",
                            conflictPolicy: .appendOnly, allowsTombstones: false)
            ])
    }

    /// A receiver on schema version 2 with the future-schema record held in its
    /// pending-skew table. The pending state is seeded through public routes only: a raw
    /// Federation enable and disable (no composition, so no state row), then the public
    /// skew-queue enqueue of the record.
    func seededReceiver(_ name: String) async throws -> Device {
        let device = try await makeDevice(name)
        let raw = FederationSyncEngine()
        try await raw.enable(manifest: CorpusKitSync.manifest(zoneIdentifier: name), storage: device.storage)
        try await raw.disable()
        try await PendingSkewQueue.enqueue(
            futureErasureRecord(), to: device.storage,
            sideTable: FederationSyncEngine.pendingSkewTable, now: tExpunge)
        return device
    }

    /// The number of entries held in the pending-skew table.
    func pendingCount(_ storage: any Storage) async throws -> Int {
        let rows = try await storage.rowStore.query(
            table: FederationSyncEngine.pendingSkewTable, where: nil, orderBy: [], limit: nil, offset: nil)
        return rows.count
    }

    // MARK: - Shared vectors and snapshots for the gates

    /// The shared identity fixture, decoded as written (`corpus_erasure_identity_vectors.json`).
    struct SharedIdentityVectors: Decodable, Sendable {
        struct Frontier: Decodable, Sendable {
            let physicalTime: Int64
            let logicalCount: Int32
            let nodeId: Int32
        }

        struct Erasure: Decodable, Sendable {
            let name: String
            let sourceId: String
            let physicalTime: Int64
            let logicalCount: Int32
            let nodeId: Int32
            let expectedUuid: UUID
        }

        struct Chunk: Decodable, Sendable {
            let name: String
            let sourceId: String
            let startOffset: Int
            let text: String
            let frontier: Frontier?
            let expectedUuid: UUID
        }

        let erasureVectors: [Erasure]
        let chunkVectors: [Chunk]
    }

    func loadSharedVectors() throws -> SharedIdentityVectors {
        let url = try #require(Bundle.module.url(
            forResource: "corpus_erasure_identity_vectors", withExtension: "json",
            subdirectory: "SharedVectors"))
        let decoder = JSONDecoder()
        decoder.keyDecodingStrategy = .convertFromSnakeCase
        return try decoder.decode(SharedIdentityVectors.self, from: Data(contentsOf: url))
    }

    /// Every column of a row as sorted `column=value` strings, so two reads compare exactly.
    func rowSnapshot(_ row: StorageRow) -> [String] {
        row.values.keys.sorted().map { "\($0)=\(String(describing: row.values[$0]))" }
    }

    /// The chunk rows of `source` as snapshots, text and hash included.
    func chunkSnapshot(_ storage: any Storage, source: String) async throws -> [[String]] {
        let rows = try await storage.rowStore.query(
            table: "chunks",
            where: .eq(Column(table: "chunks", name: "source_id"), .text(source)),
            orderBy: [], limit: nil, offset: nil)
        return rows.map(rowSnapshot).sorted { $0.joined() < $1.joined() }
    }

    /// Every row of `table` as sorted snapshots, or none when the table does not exist yet.
    func tableSnapshot(_ storage: any Storage, table: String) async throws -> [[String]] {
        try await rowsIfPresent(storage, table: table).map(rowSnapshot).sorted { $0.joined() < $1.joined() }
    }

    /// The chunk ids held by the named outbound fence table for the chunk table.
    func fencedChunkIDs(_ storage: any Storage, fenceTable: String) async throws -> Set<UUID> {
        let rows = try await rowsIfPresent(storage, table: fenceTable)
        return Set(rows.compactMap { row -> UUID? in
            guard case let .text(table)? = row["table_name"], table == "chunks" else { return nil }
            switch row["row_key"] {
            case .uuid(let id)?: return id
            case .text(let text)?: return UUID(uuidString: text)
            default: return nil
            }
        })
    }

    /// The texts of the training calls for one model, as a set (the trained input set).
    func trainedTexts(_ calls: [TrainingCall], model: String) -> Set<String> {
        Set(calls.filter { $0.modelID == model && $0.kind == "train" }.flatMap(\.texts))
    }

    /// The texts of the embed calls for one model, as a set (the embedded input set).
    func embeddedTexts(_ calls: [TrainingCall], model: String) -> Set<String> {
        Set(calls.filter { $0.modelID == model && $0.kind == "embed" }.flatMap(\.texts))
    }
}
