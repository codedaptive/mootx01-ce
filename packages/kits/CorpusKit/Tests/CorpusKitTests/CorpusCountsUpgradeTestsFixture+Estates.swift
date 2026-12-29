// Past 150 lines: the estates, seeds and snapshots for the CorpusCountsUpgrade suites' tests; one file keeps the helpers its tests share.

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import Testing

@testable import CorpusKit
import CorpusKitTestSupport

enum RetiredCountsBackend: CaseIterable, Sendable {
    case sqlite
    case inMemory
}

extension CorpusCountsUpgradeTestsFixture {
    // MARK: - Estates, seeds and snapshots

    static let retiredCountsNow = Date(timeIntervalSince1970: 1_750_000_000)
    static let riModel = "random-indexing-v1"
    static let lsaModel = "lsa-v1"

    /// Opens a fresh estate with the counts and basis schemas migrated. Pass
    /// `counts: false` or `basis: false` to leave one required table out.
    static func openEstate(_ backend: RetiredCountsBackend, label: String,
                            counts: Bool = true, basis: Bool = true) async throws -> any Storage {
        let estateID = UUID()
        let storage: any Storage
        switch backend {
        case .sqlite:
            storage = try await runBlockingTestWork {
                try SQLiteStorage(configuration: EstateConfiguration(
                    estateID: estateID,
                    backend: .sqlite(url: TestScratch.directory.appendingPathComponent(
                        "retired-counts-\(label)-\(UUID().uuidString).sqlite3"))))
            }
        case .inMemory:
            storage = InMemoryStorage(configuration: EstateConfiguration(
                estateID: estateID, backend: .inMemory))
        }
        if counts { try await storage.migrate(to: CorpusProviderCountsStore.schemaDeclaration) }
        if basis { try await storage.migrate(to: BasisStore.schemaDeclaration) }
        return storage
    }

    static func seedCounts(_ store: CorpusProviderCountsStore, _ rows: any RowStore,
                            model: String, version: String, bytes: Data) async throws {
        try await store.upsert(
            PersistedCounts(modelID: model, modelVersion: version, counts: bytes,
                            documentCount: 1, vocabSize: 1, updatedAt: retiredCountsNow),
            into: rows)
    }

    static func seedReference(_ store: CorpusProviderCountsStore, _ rows: any RowStore,
                               model: String, version: String, contentID: String) async throws {
        try await store.upsertReference(
            PersistedCountsReference(modelID: model, modelVersion: version, contentID: contentID,
                                     revision: 1, digest: "digest-\(contentID)",
                                     updatedAt: retiredCountsNow),
            into: rows)
    }

    /// Writes a reference row whose non-key fields are out of domain. The typed reader
    /// cannot decode such a row, so only a raw count can see it.
    static func seedInvalidReference(_ rows: any RowStore, model: String, version: String,
                                      contentID: String, revision: TypedValue,
                                      digest: TypedValue, updatedAt: TypedValue) async throws {
        _ = try await rows.insert(table: "corpus_provider_count_references", values: [
            "model_id": .text(model),
            "model_version": .text(version),
            "content_id": .text(contentID),
            "revision": revision,
            "digest": digest,
            "updated_at": updatedAt,
        ])
    }

    static func seedBasisPart(_ rows: any RowStore, model: String, version: String,
                               part: Int64) async throws {
        _ = try await rows.insert(table: "corpus_provider_basis", values: [
            "model_id": .text(model),
            "model_version": .text(version),
            "part_index": .int(part),
            "basis": .blob(Data([0x01, 0x02])),
            "trained_at": .timestamp(retiredCountsNow),
            "trained_chunk_count": .int(2),
        ])
    }

    /// Seeds the term-side rows that a retired counts row must never take with it.
    static func seedTermSideRows(_ rows: any RowStore, model: String, version: String) async throws {
        _ = try await rows.insert(table: "corpus_provider_vocab", values: [
            "model_id": .text(model),
            "model_version": .text(version),
            "term": .text("car"),
            "vector": .blob(Data([0, 0, 0, 0])),
        ])
        _ = try await rows.insert(table: "corpus_provider_term_dictionary", values: [
            "term_id": .int(1), "term": .text("car"), "models": .int(1),
        ])
        _ = try await rows.insert(table: "corpus_provider_term_payload", values: [
            "model_id": .int(0), "term_id": .int(1), "vector": .blob(Data([0, 0, 0, 0])),
        ])
    }

    // Primary keys give comparisons a defined row order; backend order is otherwise unspecified.
    static let snapshotPrimaryKeys: [String: [String]] = [
        "corpus_provider_counts": ["model_id", "model_version"],
        "corpus_provider_count_references": ["model_id", "model_version", "content_id"],
        "corpus_provider_term_dictionary": ["term_id"],
        "corpus_provider_term_payload": ["model_id", "term_id"],
        "corpus_provider_vocab": ["model_id", "model_version", "term"],
        "corpus_provider_basis": ["model_id", "model_version", "part_index"],
    ]

    static func snapshotOrder(for table: String) -> [OrderClause] {
        guard let keys = snapshotPrimaryKeys[table] else {
            preconditionFailure("Missing snapshot primary key for table \(table)")
        }
        return keys.map { OrderClause(column: Column(table: table, name: $0)) }
    }

    /// Reads all row values in ascending primary-key order for exact snapshot comparisons.
    static func snapshot(_ rows: any RowStore, table: String) async throws -> [[String: TypedValue]] {
        try await rows.query(table: table, where: nil, orderBy: snapshotOrder(for: table),
                             limit: nil, offset: nil)
            .map(\.values)
    }

    static func rowIsKey(_ row: [String: TypedValue], model: String, version: String) -> Bool {
        row["model_id"] == .text(model) && row["model_version"] == .text(version)
    }

    /// The counts blobs stored under one exact key: empty when the row is gone.
    static func countsBlobs(_ rows: any RowStore, model: String, version: String) async throws -> [Data] {
        try await snapshot(rows, table: "corpus_provider_counts").compactMap { row -> Data? in
            guard rowIsKey(row, model: model, version: version),
                  case let .blob(bytes)? = row["counts"] else { return nil }
            return bytes
        }
    }

    static func action(of report: CorpusCountsUpgradeReport, model: String,
                        version: String) -> CorpusCountsUpgradeAction? {
        report.observations.first { $0.modelID == model && $0.modelVersion == version }?.action
    }

    /// Asserts a typed fatal error. Any other error, or no error, is a test failure.
    static func expectStoreUnavailable<T>(_ label: String,
                                           _ body: () async throws -> T) async {
        do {
            _ = try await body()
            Issue.record("\(label) must throw CorpusKitError.storeUnavailable")
        } catch CorpusKitError.storeUnavailable {
            // The contract's typed fatal error.
        } catch {
            Issue.record("\(label) threw \(error), not CorpusKitError.storeUnavailable")
        }
    }

    /// Checks one observation against its fixture vector. A nil reason in the
    /// fixture means the reason is not pinned, so only classification and action apply.
    static func expectObservation(_ observation: CorpusCountsUpgradeObservation,
                                   vector: RetiredCountsFixtureVector, bytes: Data,
                                   referenceCount: Int, basisRowCount: Int) throws {
        let raw = [UInt8](bytes)
        let expectedClassification = try parseClassification(vector.classification)
        let expectedReason = try vector.reason.map { try parseReason($0) }
        let expectedAction = try parseAction(vector.action)
        let expectedFormat: UInt8? = raw.count >= 5 ? raw[4] : nil
        #expect(observation.modelID == vector.modelId, "\(vector.name): modelID")
        #expect(observation.modelVersion == vector.modelVersion, "\(vector.name): modelVersion")
        #expect(observation.magicHex == lowerHex(Data(bytes.prefix(4))), "\(vector.name): magicHex")
        #expect(observation.formatVersion == expectedFormat, "\(vector.name): formatVersion")
        #expect(observation.classification == expectedClassification, "\(vector.name): classification")
        if let expectedReason {
            #expect(observation.reason == expectedReason, "\(vector.name): reason")
        }
        #expect(observation.action == expectedAction, "\(vector.name): action")
        #expect(observation.referenceCount == referenceCount, "\(vector.name): referenceCount")
        #expect(observation.retiredBasisRowCount == basisRowCount,
                "\(vector.name): retiredBasisRowCount")
    }
}
