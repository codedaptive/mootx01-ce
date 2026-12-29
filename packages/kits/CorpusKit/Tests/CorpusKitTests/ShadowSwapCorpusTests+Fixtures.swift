// ShadowSwapCorpusTests fixtures shared by the split files of the suite declared in ShadowSwapCorpusTests.swift.

import Testing
import Foundation
import SynapseKit
import PersistenceKit
import CorpusKitProviders
@testable import CorpusKit
import CorpusKitTestSupport

extension ShadowSwapCorpusTests {
    /// Vector rows the RI slot writes per item: the engram row always; the float
    /// row (vectorIndex 1) via the whole-record float lane.
    static let vectorLanesPerItem: Int = {
        2
    }()

    // MARK: - Helpers
    /// Simple in-memory CorpusContentSource backed by a dictionary.
    actor SimpleContentSource: CorpusContentSource {
        private var records: [String: CorpusContentRecord] = [:]
        var shouldThrowOnFetch = false
        private var cancelOnFetch = false

        func cancelOnNextFetch() { cancelOnFetch = true }
        private(set) var lastRequestedLimit: Int?

        func put(id: String, text: String) {
            let digest = CorpusContentDigest.digest(text)
            let revision: Int64 = (records[id].map { $0.revision } ?? 0) + 1
            records[id] = CorpusContentRecord(
                id: id, revision: revision, digest: digest, text: text,
                filedAt: Date(timeIntervalSince1970: 1_000))
        }

        func record(for id: CorpusContentID) async throws -> CorpusContentRecord? {
            if shouldThrowOnFetch { throw ContentSourceError.forcedError }
            if cancelOnFetch {
                cancelOnFetch = false
                withUnsafeCurrentTask { $0?.cancel() }
            }
            return records[id]
        }

        func activeContentIDs() async throws -> [CorpusContentID] {
            records.keys.sorted()
        }

        func activeContentIDs(limit: Int) async throws -> [CorpusContentID] {
            lastRequestedLimit = limit
            return Array(records.keys.sorted().prefix(limit))
        }

        func changes(since cursor: String?, limit: Int) async throws -> CorpusContentChangeBatch {
            // No-op: reindex tests go through activeContentIDs + record(for:),
            // not the change-feed path.
            .empty
        }

        func throwOnNextFetch() {
            shouldThrowOnFetch = true
        }

        private struct ContentSourceError: Error {
            static let forcedError = ContentSourceError()
        }
    }

    /// Query the SQLite `vector_generations` table to read the current
    /// serving_generation for a given modelID. Returns nil if no row exists
    /// (which is the canonical initial state — no swap has occurred yet).
    static func servingGeneration(storage: any Storage, modelID: String) async throws -> Int64? {
        let rows = try await storage.rowStore.query(
            table: "vector_generations",
            where: .eq(Column(table: "vector_generations", name: "model_id"), .text(modelID)),
            orderBy: [],
            limit: 1,
            offset: nil
        )
        guard let row = rows.first else { return nil }
        // serving_generation is stored as an integer column.
        switch row.values["serving_generation"] {
        case .int(let v): return v
        case .text(let s): return Int64(s)
        default: return nil
        }
    }

    /// Count ALL rows in `vectors` for a specific model_id, regardless of generation.
    /// Includes both serving and pending-reclaim rows.
    static func vectorRowCount(storage: any Storage, modelID: String) async throws -> Int {
        let rows = try await storage.rowStore.query(
            table: "vectors",
            where: .eq(Column(table: "vectors", name: "model_id"), .text(modelID)),
            orderBy: [],
            limit: nil,
            offset: nil
        )
        return rows.count
    }

    /// Build a CorpusContentEngine with one trainable RI slot.
    /// Storage is shared so callers can inspect the underlying tables.
    static func makeRIEngine(
        storage: any Storage,
        source: any CorpusContentSource
    ) async throws -> CorpusContentEngine {
        let config = try CorpusContentConfiguration(mode: .standalone, indexUnit: .wholeContent)
        let provider = RandomIndexingProvider()
        // No pre-training: the engine trains the basis on first reindex(force:true).
        // indexContent skips vector writes until the basis is persisted; this is
        // normal engine behaviour, and it is why the test needs two reindex passes.
        return try await CorpusContentEngine(
            storage: storage,
            configuration: config,
            source: source,
            models: [.randomIndexing(provider: provider)]
        )
    }
}
