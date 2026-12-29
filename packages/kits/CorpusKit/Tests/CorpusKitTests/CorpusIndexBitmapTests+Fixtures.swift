// CorpusIndexBitmapTests fixtures shared by the split files of the suite declared in CorpusIndexBitmapTests.swift.

import CorpusKitTestSupport
import Testing
import Foundation
import PersistenceKit
@testable import PersistenceKitSQLite
import CorpusKitProviders
@testable import CorpusKit

extension CorpusIndexBitmapTests {
    // MARK: - Shared fixtures
    static let t0 = Date(timeIntervalSince1970: 1_720_000_000)

    /// Migrate only the index-state schema and return a live store over real SQLite.
    /// Used by tests that exercise the store in isolation (no engine).
    static func makeStateStore() async throws -> (CorpusIndexStateStore, any Storage) {
        let storage = try makeScratchStorage()
        try await storage.migrate(to: CorpusIndexStateStore.schemaDeclaration)
        return (CorpusIndexStateStore(storage: storage), storage)
    }

    /// Insert a minimal active-content checkpoint row directly via the store.
    static func insertActiveState(
        store: CorpusIndexStateStore,
        contentID: String,
        bitmap: Int64,
        now: Date = t0
    ) async throws {
        try await store.advance(CorpusIndexState(
            contentID: contentID, revision: 1, digest: "d-\(contentID)",
            indexVersion: 2, appliedCursor: nil, updatedAt: now,
            operationalBitmap: bitmap))
    }

    static let t1 = Date(timeIntervalSince1970: 1_720_001_000)
}
