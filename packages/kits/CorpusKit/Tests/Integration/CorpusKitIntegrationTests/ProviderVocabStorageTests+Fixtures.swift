// ProviderVocabStorageTests fixtures shared by the split files of the suite declared in ProviderVocabStorageTests.swift.
// Past 150 lines: the setup for ProviderVocabStorageTests's tests; one file keeps the helpers its tests share.

import Testing
import Foundation
import CorpusKit
import PersistenceKit
import PersistenceKitSQLite
import SynapseKit
import CorpusKitTestSupport
import CorpusKitProviders

extension ProviderVocabStorageTests {
    func scratch() throws -> any Storage {
        try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(
                url: TestScratch.directory
                    .appendingPathComponent("corpuskit-vocab-\(UUID().uuidString).sqlite3"),
                busyTimeout: 5.0)))
    }

    /// The v2 shape: counts blob only, no term table.
    var legacySchemaV2: SchemaDeclaration {
        SchemaDeclaration(
            kitID: "CorpusKitCounts",
            version: 2,
            tables: [
                TableDeclaration(
                    name: "corpus_provider_counts",
                    columns: [
                        .text("model_id", nullable: false),
                        .text("model_version", nullable: false),
                        .blob("counts", nullable: false),
                        .int("doc_count", nullable: false),
                        .int("vocab_size", nullable: false),
                        .timestamp("updated_at", nullable: false),
                        .json("ext", nullable: true)
                    ],
                    primaryKey: ["model_id", "model_version"]
                ),
                TableDeclaration(
                    name: "corpus_provider_count_references",
                    columns: [
                        .text("model_id", nullable: false),
                        .text("model_version", nullable: false),
                        .text("content_id", nullable: false),
                        .int("revision", nullable: false),
                        .text("digest", nullable: false),
                        .timestamp("updated_at", nullable: false),
                        .json("ext", nullable: true)
                    ],
                    primaryKey: ["model_id", "model_version", "content_id"]
                )
            ],
            indices: [],
            migrations: []
        )
    }

    /// One term's payload, the same width RandomIndexing writes: 2048 f32.
    func vector(seed: UInt8) -> Data {
        Data((0..<8192).map { UInt8(($0 &+ Int(seed)) % 251) })
    }

    /// Runs one `persistCounts` call through a caller-supplied transaction, recording every
    /// row-store call the store makes into `log`. With `commit` false the block throws after
    /// the persist, so the transaction discards every write it made.
    func persist(
        into storage: any Storage,
        store: CorpusProviderCountsStore,
        provider: any TrainableEmbeddingBasis,
        documentCount: Int,
        vocabSize: Int,
        updatedAt: Date,
        commit: Bool,
        recordedIn log: TableAccessLog
    ) async throws {
        let modelID = self.modelID
        let modelVersion = self.modelVersion
        do {
            try await storage.transaction { (tx: any StorageTransaction) async throws -> Void in
                try await store.persistCounts(
                    provider: provider,
                    modelID: modelID,
                    modelVersion: modelVersion,
                    documentCount: documentCount,
                    vocabSize: vocabSize,
                    updatedAt: updatedAt,
                    into: RecordingRowStore(backing: tx.rowStore, log: log))
                if !commit {
                    throw RollbackRequested()
                }
            }
        } catch is RollbackRequested {
            // The rollback phase: the transaction has discarded its writes.
        }
    }

    /// Every call the log recorded against `corpus_provider_vocab`, in call order, as labels.
    func vocabAccesses(in log: TableAccessLog) async -> [String] {
        let calls = await log.calls
        return calls.filter { $0.table == "corpus_provider_vocab" }.map(\.label)
    }

    /// A term-to-vector map, so payload sets compare independently of read order.
    func termMap(_ entries: [(term: String, vector: Data)]) -> [String: Data] {
        Dictionary(entries.map { ($0.term, $0.vector) }, uniquingKeysWith: { first, _ in first })
    }

    // MARK: - Recording row store for the persist-path tests
    /// One row-store call made during a persist: the operation and the table it named.
    struct RowStoreCall: Sendable, Equatable {
        enum Operation: String, Sendable, Equatable {
            case insert, upsert, update, delete, query, count, querySkipCorrupt
            case insertSync, upsertSync, deleteSync
        }

        let operation: Operation
        let table: String

        /// The label failure messages print, for example `delete corpus_provider_vocab`.
        var label: String { "\(operation.rawValue) \(table)" }
    }

    /// Collects the row-store calls one persist made. An actor, so the recording wrapper is
    /// Sendable without a lock.
    actor TableAccessLog {
        private var recorded: [RowStoreCall] = []

        func record(_ operation: RowStoreCall.Operation, table: String) {
            recorded.append(RowStoreCall(operation: operation, table: table))
        }

        var calls: [RowStoreCall] { recorded }
    }

    /// A row store that records each call's operation and table, then forwards the call
    /// unchanged to `backing`. It adds no behaviour of its own, so what it records is exactly
    /// what the store asks of the row store it was given.
    struct RecordingRowStore: RowStore {
        let backing: any RowStore
        let log: TableAccessLog

        func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
            await log.record(.insert, table: table)
            return try await backing.insert(table: table, values: values)
        }

        @discardableResult
        func upsert(
            table: String, values: [String: TypedValue], conflictColumns: [String]
        ) async throws -> RowHandle {
            await log.record(.upsert, table: table)
            return try await backing.upsert(
                table: table, values: values, conflictColumns: conflictColumns)
        }

        @discardableResult
        func update(
            table: String, values: [String: TypedValue], where predicate: StoragePredicate
        ) async throws -> Int {
            await log.record(.update, table: table)
            return try await backing.update(table: table, values: values, where: predicate)
        }

        func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
            await log.record(.delete, table: table)
            return try await backing.delete(table: table, where: predicate)
        }

        func query(
            table: String,
            where predicate: StoragePredicate?,
            orderBy: [OrderClause],
            limit: Int?,
            offset: Int?
        ) async throws -> [StorageRow] {
            await log.record(.query, table: table)
            return try await backing.query(
                table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
        }

        func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
            await log.record(.count, table: table)
            return try await backing.count(table: table, where: predicate)
        }

        func querySkipCorrupt(
            table: String,
            where predicate: StoragePredicate?,
            orderBy: [OrderClause],
            limit: Int?,
            offset: Int?,
            columns: [String]?
        ) async throws -> (rows: [StorageRow], skipped: Int) {
            await log.record(.querySkipCorrupt, table: table)
            return try await backing.querySkipCorrupt(
                table: table, where: predicate, orderBy: orderBy,
                limit: limit, offset: offset, columns: columns)
        }

        func query(
            table: String,
            where predicate: StoragePredicate?,
            orderBy: [OrderClause],
            limit: Int?,
            offset: Int?,
            columns: [String]?
        ) async throws -> [StorageRow] {
            await log.record(.query, table: table)
            return try await backing.query(
                table: table, where: predicate, orderBy: orderBy,
                limit: limit, offset: offset, columns: columns)
        }

        @discardableResult
        func insertSync(table: String, values: [String: TypedValue]) async throws -> RowHandle {
            await log.record(.insertSync, table: table)
            return try await backing.insertSync(table: table, values: values)
        }

        @discardableResult
        func upsertSync(
            table: String, values: [String: TypedValue], conflictColumns: [String]
        ) async throws -> RowHandle {
            await log.record(.upsertSync, table: table)
            return try await backing.upsertSync(
                table: table, values: values, conflictColumns: conflictColumns)
        }

        @discardableResult
        func deleteSync(table: String, where predicate: StoragePredicate) async throws -> Int {
            await log.record(.deleteSync, table: table)
            return try await backing.deleteSync(table: table, where: predicate)
        }
    }

    /// Thrown by the rollback phase so its transaction discards the writes it made.
    struct RollbackRequested: Error {}

    /// The three-text corpus `decomposeRoundTrips` also trains on.
    static let decompositionCorpus = [
        "alpha beta gamma delta",
        "beta gamma epsilon",
        "gamma delta zeta eta theta"
    ]

    /// The canonical keyword tokens of `decompositionCorpus`, each once. RandomIndexing
    /// folds every token into its vocabulary, so this is the term set its decomposition
    /// must carry.
    static let decompositionTerms: Set<String> = [
        "alpha", "beta", "gamma", "delta", "epsilon", "zeta", "eta", "theta"
    ]

    /// Fixed nonempty whole blob for the non-decomposing provider: eight binary bytes
    /// (including 0x00 and 0xFF) followed by ASCII. The store treats it as opaque bytes.
    static let wholeBlobFixture =
        Data([0x57, 0x42, 0x31, 0x00, 0xFF, 0x80, 0x7F, 0x01])
        + Data("whole-blob-fixture-v1".utf8)

    /// A provider whose counts persist as one whole blob, because `decomposeCounts()` is nil.
    /// Its counts blob is fixed bytes, so the stored value can be pinned exactly. The training
    /// and basis members are inert: persist uses only the counts seam.
    final class WholeBlobCountsProvider: TrainableEmbeddingBasis {
        private let blob: Data

        init(blob: Data) {
            self.blob = blob
        }

        func trainOnCorpus(texts: [String]) {}
        func accumulateTraining(texts: [String]) {}
        func finalizeTraining() {}
        func serializeBasis() -> Data { Data() }

        func reconstructBasis(from basis: Data) throws -> any EmbeddingProvider & Sendable {
            throw CorpusKitError.decodingFailure("WholeBlobCountsProvider reconstructs no basis")
        }

        func releaseBasis() {}
        func addToCounts(text: String) {}
        func serializeCounts() -> Data { blob }
        func restoreCounts(from data: Data) throws {}
        var countsVocabularySize: Int { 0 }
    }
}
