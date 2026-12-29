// SharedVectorStoreTests fixtures shared by the split files of the suite declared in SharedVectorStoreTests.swift.

import CorpusKitTestSupport
import Testing
import Foundation
@testable import CorpusKit
import CorpusKitProviders
import PersistenceKit
import PersistenceKitSQLite
import SynapseKit

extension SharedVectorStoreTests {
    /// A fresh database path inside the test case's scratch directory.
    func scratchDatabaseURL() -> URL {
        TestScratch.directory
            .appendingPathComponent("shared-vector-store-\(UUID().uuidString).sqlite3")
    }

    /// Opens a file-backed SQLite storage. Returns the concrete class because
    /// `VectorStore.shared(for:)` requires a class instance (`any Storage & AnyObject`).
    func openStorage(at url: URL) throws -> SQLiteStorage {
        try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: url, busyTimeout: 5.0)))
    }

    /// Runs `open` and returns the error it threw, or nil when it returned normally.
    func errorThrown(by open: () async throws -> Void) async -> (any Error)? {
        do {
            try await open()
            return nil
        } catch {
            return error
        }
    }

    /// Records a failure unless `caught` is `CorpusKitError.invalidConfiguration`.
    /// The associated message is not pinned: only the case is part of the contract.
    func expectInvalidConfiguration(
        _ caught: (any Error)?,
        opener: String,
        sourceLocation: SourceLocation = #_sourceLocation
    ) {
        guard let caught else {
            Issue.record(
                "\(opener) returned normally; expected CorpusKitError.invalidConfiguration because the storage already holds a VectorStore with a different sidecar",
                sourceLocation: sourceLocation)
            return
        }
        guard let kitError = caught as? CorpusKitError,
              case .invalidConfiguration = kitError else {
            Issue.record(
                "\(opener) threw \(caught); expected CorpusKitError.invalidConfiguration",
                sourceLocation: sourceLocation)
            return
        }
    }

    /// Builds a VectorStore for `storage` with a sidecar that is NOT the one
    /// CorpusKit derives for it. The caller must keep the returned store alive:
    /// the registry holds stores weakly, so a released squatter no longer blocks
    /// a later opener.
    func holdForeignSidecarStore(on storage: SQLiteStorage) throws -> VectorStore {
        let foreignSidecar = TestScratch.directory
            .appendingPathComponent("foreign-squatter-\(UUID().uuidString).vectors.vec")
        return try VectorStore.shared(for: storage, sidecarURL: foreignSidecar)
    }

    /// A value-type `Storage` over a real SQLite database. Every requirement forwards to
    /// the inner `SQLiteStorage`, so the data is genuine; the object itself is a struct and
    /// has no instance identity. `VectorStore.shared(for:)` keys on identity, so the
    /// lookup must refuse this type rather than key it on a boxed copy.
    struct ValueStorage: Storage {
        let inner: SQLiteStorage

        var configuration: EstateConfiguration { inner.configuration }
        var rowStore: any RowStore { inner.rowStore }
        var blobStore: any BlobStore { inner.blobStore }
        var auditLog: any AuditLog { inner.auditLog }
        var observer: any StorageObserver { inner.observer }
        var datasetStore: any DatasetStore { inner.datasetStore }
        func open(schema: SchemaDeclaration) async throws { try await inner.open(schema: schema) }
        func openExisting(schema: SchemaDeclaration) async throws { try await inner.openExisting(schema: schema) }
        func close() async { await inner.close() }
        func transaction<T: Sendable>(isolation: IsolationLevel, _ block: @Sendable (any StorageTransaction) async throws -> T) async throws -> T {
            try await inner.transaction(isolation: isolation, block)
        }
        func withBulkWrites<T: Sendable>(_ body: @Sendable () async throws -> T) async throws -> T {
            try await inner.withBulkWrites(body)
        }
        func withDeferredCheckpoints<T: Sendable>(walPages: Int, _ body: @Sendable () async throws -> T) async throws -> T {
            try await inner.withDeferredCheckpoints(walPages: walPages, body)
        }
        func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot {
            try await inner.captureInventorySnapshot(limits: limits)
        }
        func currentSchemaVersion() async throws -> Int { try await inner.currentSchemaVersion() }
        func currentSchemaVersion(for kitID: String) async throws -> Int { try await inner.currentSchemaVersion(for: kitID) }
        func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
            try await inner.renameSchemaKit(from: oldKitID, to: newKitID)
        }
        func migrate(to schema: SchemaDeclaration) async throws { try await inner.migrate(to: schema) }
    }

    /// The attached whole-content configuration. A frozen engine accepts only attached
    /// mode, and its open reads the attached schema from the storage (`openExisting`)
    /// before the store lookup runs.
    func attachedConfiguration() throws -> CorpusContentConfiguration {
        try CorpusContentConfiguration(mode: .attached, indexUnit: .wholeContent)
    }

    /// An attached-mode content source that holds no content. The attached openers in these
    /// tests only open, migrate and resolve their store; no record is read from the source.
    actor EmptyContentSource: CorpusContentSource {
        func record(for id: CorpusContentID) async throws -> CorpusContentRecord? { nil }
        func activeContentIDs() async throws -> [CorpusContentID] { [] }
        func changes(since cursor: String?, limit: Int) async throws -> CorpusContentChangeBatch { .empty }
    }
}
