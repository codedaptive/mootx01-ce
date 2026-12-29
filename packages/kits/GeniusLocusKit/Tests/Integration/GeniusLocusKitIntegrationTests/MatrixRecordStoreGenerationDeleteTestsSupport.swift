import Foundation
import Testing
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

// Shared setup for the MatrixRecordStoreGenerationDeleteTests suite: the stage date, the small and
// large tiers, the per-generation row count, and the storage whose row store fires a hook after the
// first matrix_cells page.

let matrixTestDate = Date(timeIntervalSince1970: 1)

extension MatrixRecordStoreGenerationDeleteTests {
    func smallTier() -> MatrixTier {
        MatrixTier(fieldPresence: [
            MatrixFieldCell(fieldPath: "alpha", bitPosition: 1): 2,
            MatrixFieldCell(fieldPath: "beta", bitPosition: 3): 4,
            MatrixFieldCell(fieldPath: "gamma", bitPosition: 5): 6
        ], coOccurrence: [:], temporalCausality: [:], liveRowCount: 6,
           lastHLC: .zero, temporalWatermarkHLC: .zero,
           coOccurrenceDecayed: [:], temporalCausalityDecayed: [:], decayedAsOfMs: 0)
    }

    func largeTier() -> MatrixTier {
        var cells: [MatrixFieldCell: Int64] = [:]
        for i in 0..<257 {
            cells[MatrixFieldCell(fieldPath: "field-\(i)", bitPosition: 0)] = 1
        }
        return MatrixTier(fieldPresence: cells, coOccurrence: [:], temporalCausality: [:],
            liveRowCount: 1, lastHLC: .zero, temporalWatermarkHLC: .zero,
            coOccurrenceDecayed: [:], temporalCausalityDecayed: [:], decayedAsOfMs: 0)
    }

    func generationPredicate(_ table: String, _ estateID: UUID, _ generation: String) -> StoragePredicate {
        .and([
            .eq(Column(table: table, name: "estate_id"), .text(estateID.uuidString.lowercased())),
            .eq(Column(table: table, name: "generation"), .text(generation))
        ])
    }

    func rowCount(_ storage: any Storage, _ table: String, _ estateID: UUID, _ generation: String) async throws -> Int {
        try await storage.rowStore.count(table: table, where: generationPredicate(table, estateID, generation))
    }
}

actor FirstPageHook {
    private var hook: (@Sendable () async throws -> Void)?
    init(_ hook: @escaping @Sendable () async throws -> Void) { self.hook = hook }
    func fire() async throws {
        let action = hook
        hook = nil
        try await action?()
    }
}

private struct HookedRows: RowStore {
    let inner: any RowStore
    let hook: FirstPageHook

    func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        try await inner.insert(table: table, values: values)
    }
    func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        try await inner.upsert(table: table, values: values, conflictColumns: conflictColumns)
    }
    func update(table: String, values: [String: TypedValue], where predicate: StoragePredicate) async throws -> Int {
        try await inner.update(table: table, values: values, where: predicate)
    }
    func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
        try await inner.delete(table: table, where: predicate)
    }
    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?) async throws -> [StorageRow] {
        let rows = try await inner.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
        if table == "matrix_cells" { try await hook.fire() }
        return rows
    }
    func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
        try await inner.count(table: table, where: predicate)
    }
}

struct HookedStorage: Storage {
    let inner: any Storage
    let hook: FirstPageHook
    var configuration: EstateConfiguration { inner.configuration }
    var rowStore: any RowStore { HookedRows(inner: inner.rowStore, hook: hook) }
    var blobStore: any BlobStore { inner.blobStore }
    var auditLog: any AuditLog { inner.auditLog }
    var observer: any StorageObserver { inner.observer }
    func open(schema: SchemaDeclaration) async throws { try await inner.open(schema: schema) }
    func close() async { await inner.close() }
    func hasNoTables() async throws -> Bool { try await inner.hasNoTables() }
    func transaction<T: Sendable>(isolation: IsolationLevel, _ block: @Sendable (any StorageTransaction) async throws -> T) async throws -> T {
        try await inner.transaction(isolation: isolation, block)
    }
    func currentSchemaVersion() async throws -> Int { try await inner.currentSchemaVersion() }
    func currentSchemaVersion(for kitID: String) async throws -> Int { try await inner.currentSchemaVersion(for: kitID) }
    func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        try await inner.renameSchemaKit(from: oldKitID, to: newKitID)
    }
    func migrate(to schema: SchemaDeclaration) async throws { try await inner.migrate(to: schema) }
}
