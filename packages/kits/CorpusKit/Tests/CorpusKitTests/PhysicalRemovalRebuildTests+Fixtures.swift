// PhysicalRemovalRebuildTests fixtures shared by the split files of the suite declared in PhysicalRemovalRebuildTests.swift.
// Past 150 lines: the setup for PhysicalRemovalRebuildTests's tests; one file keeps the helpers its tests share.

import Testing
import Foundation
import Synchronization
import PersistenceKit
import SynapseKit
import CorpusKitProviders
import CorpusKitTestSupport
@_spi(EstateMaintenance) import CorpusKit

extension PhysicalRemovalRebuildTests {
    /// The modelID of `EmbeddingModel.deterministic`'s provider
    /// (EmbeddingModel+MakeProvider.swift:44, the `.deterministic` case of the
    /// provider factory). It is a stateless slot: it
    /// does not conform to `TrainableEmbeddingBasis`, so its rows are never swapped
    /// through a shadow generation.
    static let statelessModelID = "corpus-deterministic-v1"

    /// The modelID of `RandomIndexingProvider()` (RandomIndexingProvider.swift, default
    /// `modelID`). It is a trainable slot: each reindex retrains it and writes its rows
    /// to a shadow generation that is then published.
    static let trainableModelID = "random-indexing-v1"

    /// The vector lanes the engine writes and claims for a whole-content record
    /// (`CorpusContentEngine.claimedLanes`).
    static let claimedLanes: [Int64] = [0, 1]

    static let now = Date(timeIntervalSince1970: 1_700_000_000)

    static let keptID = "kept-harbour"

    static let keptText = "harbour lights"

    static let otherKeptID = "kept-bakery"

    static let otherKeptText = "bakery bread"

    static let removedID = "gone-ledger"

    static let removedText = "ledger oats"

    /// A content source whose removals are physical: `drop(_:)` deletes a record and
    /// journals no change, so the engine sees the removal only as a missing active ID.
    actor PhysicalRemovalSource: CorpusContentSource {
        private var records: [CorpusContentID: CorpusContentRecord]

        init(_ records: [CorpusContentRecord]) {
            self.records = Dictionary(uniqueKeysWithValues: records.map { ($0.id, $0) })
        }

        func drop(_ id: CorpusContentID) {
            records[id] = nil
        }

        func record(for id: CorpusContentID) async throws -> CorpusContentRecord? {
            records[id]
        }

        func activeContentIDs() async throws -> [CorpusContentID] {
            records.keys.sorted()
        }

        /// Removal is not journaled, so there is no change feed to read.
        func changes(since cursor: String?, limit: Int) async throws -> CorpusContentChangeBatch {
            .empty
        }
    }

    static func physicalRecord(_ id: String, _ text: String) -> CorpusContentRecord {
        CorpusContentRecord(
            id: id, revision: 1, digest: CorpusContentDigest.digest(text), text: text,
            filedAt: Date(timeIntervalSince1970: 1_000))
    }

    /// One engine over the three records, after `reindex(now:)` has indexed them.
    struct Fixture {
        let storage: any Storage
        let source: PhysicalRemovalSource
        let engine: CorpusContentEngine
    }

    /// `storage` is the estate the engine opens; nil means a fresh scratch estate.
    static func indexedFixture(
        models: [EmbeddingModel], storage given: (any Storage)? = nil
    ) async throws -> Fixture {
        let storage = try await runBlockingTestWork { try given ?? makeScratchStorage() }
        let source = PhysicalRemovalSource([
            physicalRecord(keptID, keptText),
            physicalRecord(otherKeptID, otherKeptText),
            physicalRecord(removedID, removedText),
        ])
        let engine = try await CorpusContentEngine(
            storage: storage,
            configuration: try CorpusContentConfiguration(mode: .standalone, indexUnit: .wholeContent),
            source: source,
            models: models)
        try await engine.reindex(now: now)
        return Fixture(storage: storage, source: source, engine: engine)
    }

    /// Both slot kinds in one engine: the stateless deterministic slot and the trainable
    /// Random Indexing slot. A fresh provider per call, so each fixture owns its own.
    static func mixedModels() -> [EmbeddingModel] {
        [.deterministic, .randomIndexing(provider: RandomIndexingProvider())]
    }

    /// One `vectors` row, read back as the fields the contract names.
    struct VectorRow: Sendable {
        let itemID: String
        let modelID: String
        let vectorIndex: Int64
        let generation: Int64
    }

    /// Every `vectors` row matching `predicate`, across all generations.
    static func vectorRows(
        _ storage: any Storage, where predicate: StoragePredicate?
    ) async throws -> [VectorRow] {
        let rows = try await storage.rowStore.query(
            table: "vectors", where: predicate, orderBy: [], limit: nil, offset: nil)
        return rows.compactMap { row -> VectorRow? in
            guard case let .text(itemID)? = row["item_id"],
                  case let .text(modelID)? = row["model_id"],
                  case let .int(vectorIndex)? = row["vector_index"],
                  case let .int(generation)? = row["generation"] else { return nil }
            return VectorRow(itemID: itemID, modelID: modelID,
                             vectorIndex: vectorIndex, generation: generation)
        }
    }

    /// Every row, in any generation and model, that belongs to `itemID`.
    static func rowsOf(_ itemID: String, _ storage: any Storage) async throws -> [VectorRow] {
        try await vectorRows(storage, where: .eq(Column(table: "vectors", name: "item_id"), .text(itemID)))
    }

    /// Drops `removedID` from the source without journaling a change, then runs the
    /// rebuild. Returns the IDs that were indexed before the drop and are no longer
    /// active. The IDs are read before the rebuild, so the rebuild cannot change what
    /// counts as "indexed before".
    static func physicallyRemove(_ fixture: Fixture) async throws -> Set<CorpusContentID> {
        let indexedBefore = try await fixture.engine.indexedContentIDs()
        await fixture.source.drop(removedID)
        _ = try await fixture.engine.rebuildAfterPhysicalRemoval(now: now)
        let active = try await fixture.source.activeContentIDs()
        return Set(indexedBefore).subtracting(active)
    }

    /// The modelVersion of the `.deterministic` provider
    /// (EmbeddingModel+MakeProvider.swift:44, the `.deterministic` case of the
    /// provider factory). A claim key carries it, and the
    /// engine matches a claim only when the version agrees.
    static let statelessModelVersion = "1.0.0"

    /// The consumer name of a lane other than the corpus. Any name other than
    /// `CorpusContentEngine.claimsConsumer` ("corpus") counts as another consumer.
    static let foreignConsumer = "foreign-lane"

    /// The modelVersion of `RandomIndexingProvider()`'s default (RandomIndexingProvider.swift).
    static let trainableModelVersion = "1.1.0"

    // MARK: - Fault injection (test double)
    struct BasisDeleteInjectedFault: Error {}

    /// The armed switch, shared by the storage, its transactions and their row stores.
    final class BasisDeleteFault: Sendable {
        private let armed = Mutex(false)

        var isArmed: Bool { armed.withLock { $0 } }

        func arm() { armed.withLock { $0 = true } }
    }

    /// Forwards every call to `inner`, except that a delete on `corpus_provider_basis`
    /// throws once the fault is armed. Used for the storage's own row store and for the
    /// row store a transaction hands to its block alike.
    struct BasisDeleteFaultRows: RowStore {
        let inner: any RowStore
        let fault: BasisDeleteFault

        func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
            try await inner.insert(table: table, values: values)
        }

        func upsert(table: String, values: [String: TypedValue],
                    conflictColumns: [String]) async throws -> RowHandle {
            try await inner.upsert(table: table, values: values, conflictColumns: conflictColumns)
        }

        func update(table: String, values: [String: TypedValue],
                    where predicate: StoragePredicate) async throws -> Int {
            try await inner.update(table: table, values: values, where: predicate)
        }

        func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
            if fault.isArmed, table == "corpus_provider_basis" { throw BasisDeleteInjectedFault() }
            return try await inner.delete(table: table, where: predicate)
        }

        func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
                   limit: Int?, offset: Int?) async throws -> [StorageRow] {
            try await inner.query(table: table, where: predicate, orderBy: orderBy,
                                  limit: limit, offset: offset)
        }

        func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
                   limit: Int?, offset: Int?, columns: [String]?) async throws -> [StorageRow] {
            try await inner.query(table: table, where: predicate, orderBy: orderBy,
                                  limit: limit, offset: offset, columns: columns)
        }

        func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
            try await inner.count(table: table, where: predicate)
        }

        func querySkipCorrupt(table: String, where predicate: StoragePredicate?,
                              orderBy: [OrderClause], limit: Int?, offset: Int?,
                              columns: [String]?) async throws -> (rows: [StorageRow], skipped: Int) {
            try await inner.querySkipCorrupt(table: table, where: predicate, orderBy: orderBy,
                                             limit: limit, offset: offset, columns: columns)
        }
    }

    struct BasisDeleteFaultTransaction: StorageTransaction {
        let inner: any StorageTransaction
        let fault: BasisDeleteFault

        var rowStore: any RowStore { BasisDeleteFaultRows(inner: inner.rowStore, fault: fault) }
        var blobStore: any BlobStore { inner.blobStore }
        var auditLog: any AuditLog { inner.auditLog }
    }

    /// Forwards everything to the real storage, routing its row store and every
    /// transaction's row store through the armed basis-delete fault.
    final class BasisDeleteFaultStorage: Storage, @unchecked Sendable {
        let inner: any Storage
        let fault: BasisDeleteFault

        init(inner: any Storage, fault: BasisDeleteFault) {
            self.inner = inner
            self.fault = fault
        }

        var configuration: EstateConfiguration { inner.configuration }
        var rowStore: any RowStore { BasisDeleteFaultRows(inner: inner.rowStore, fault: fault) }
        var blobStore: any BlobStore { inner.blobStore }
        var auditLog: any AuditLog { inner.auditLog }
        var observer: any StorageObserver { inner.observer }
        var datasetStore: any DatasetStore { get throws { try inner.datasetStore } }
        func open(schema: SchemaDeclaration) async throws { try await inner.open(schema: schema) }
        func openExisting(schema: SchemaDeclaration) async throws {
            try await inner.openExisting(schema: schema)
        }
        func close() async { await inner.close() }

        func transaction<T: Sendable>(
            isolation: IsolationLevel,
            _ block: @Sendable (any StorageTransaction) async throws -> T
        ) async throws -> T {
            let fault = self.fault
            return try await inner.transaction(isolation: isolation) { tx in
                try await block(BasisDeleteFaultTransaction(inner: tx, fault: fault))
            }
        }

        func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot {
            try await inner.captureInventorySnapshot(limits: limits)
        }
        func currentSchemaVersion() async throws -> Int { try await inner.currentSchemaVersion() }
        func currentSchemaVersion(for kitID: String) async throws -> Int {
            try await inner.currentSchemaVersion(for: kitID)
        }
        func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws
            -> SchemaKitRenameOutcome {
            try await inner.renameSchemaKit(from: oldKitID, to: newKitID)
        }
        func migrate(to schema: SchemaDeclaration) async throws {
            try await inner.migrate(to: schema)
        }
    }

    /// The (model_id, model_version) keys of every row in `table`, read from `storage`.
    func modelKeys(_ table: String, _ storage: any Storage) async throws -> Set<String> {
        let rows = try await storage.rowStore.query(
            table: table, where: nil, orderBy: [], limit: nil, offset: nil)
        return Set(rows.compactMap { row -> String? in
            guard case let .text(modelID)? = row["model_id"],
                  case let .text(modelVersion)? = row["model_version"] else { return nil }
            return "\(modelID)@\(modelVersion)"
        })
    }
}
