import Foundation
import PersistenceKit

let redactionConnectionString = "postgres://moot_user:s3cretPW@db.example:5432/estate"

struct SecretBearingDriverFailure: Error, CustomStringConvertible {
    var description: String {
        "connect to postgres://moot_user:s3cretPW@db.example:5432/estate failed: password s3cretPW rejected"
    }
}

let secretBearingStorageError = StorageError.backendUnavailable(
    reason: "auth failed for moot_user:s3cretPW at postgres://moot_user:s3cretPW@db.example:5432/estate")

struct SecretThrowingRowStore: RowStore {
    func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        throw secretBearingStorageError
    }

    func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        throw secretBearingStorageError
    }

    func update(table: String, values: [String: TypedValue], where: StoragePredicate) async throws -> Int {
        throw secretBearingStorageError
    }

    func delete(table: String, where: StoragePredicate) async throws -> Int {
        throw secretBearingStorageError
    }

    func query(
        table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?
    ) async throws -> [StorageRow] {
        throw secretBearingStorageError
    }

    func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
        throw secretBearingStorageError
    }

    func countGrouped(table: String, groupBy: GroupKey, where predicate: StoragePredicate?) async throws -> [RowGroupCount] {
        throw secretBearingStorageError
    }

    func querySkipCorrupt(
        table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?,
        columns: [String]?
    ) async throws -> (rows: [StorageRow], skipped: Int) {
        throw secretBearingStorageError
    }

    func query(
        table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?,
        columns: [String]?
    ) async throws -> [StorageRow] {
        throw secretBearingStorageError
    }

    func insertSync(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        throw secretBearingStorageError
    }

    func upsertSync(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        throw secretBearingStorageError
    }

    func deleteSync(table: String, where predicate: StoragePredicate) async throws -> Int {
        throw secretBearingStorageError
    }
}

enum RedactingRowStoreCall: CaseIterable, Sendable {
    case insert, upsert, update, delete, query, count, countGrouped, querySkipCorrupt, projectedQuery
    case insertSync, upsertSync, deleteSync

    func run(on store: any RowStore) async throws {
        let all = StoragePredicate.isTrue
        switch self {
        case .insert: _ = try await store.insert(table: "t", values: [:])
        case .upsert: try await store.upsert(table: "t", values: [:], conflictColumns: ["id"])
        case .update: try await store.update(table: "t", values: [:], where: all)
        case .delete: _ = try await store.delete(table: "t", where: all)
        case .query: _ = try await store.query(table: "t", where: nil, orderBy: [], limit: nil, offset: nil)
        case .count: _ = try await store.count(table: "t", where: nil)
        case .countGrouped: _ = try await store.countGrouped(table: "t", groupBy: .column("id"), where: nil)
        case .querySkipCorrupt:
            _ = try await store.querySkipCorrupt(
                table: "t", where: nil, orderBy: [], limit: nil, offset: nil, columns: nil)
        case .projectedQuery:
            _ = try await store.query(table: "t", where: nil, orderBy: [], limit: nil, offset: nil, columns: ["id"])
        case .insertSync: _ = try await store.insertSync(table: "t", values: [:])
        case .upsertSync: _ = try await store.upsertSync(table: "t", values: [:], conflictColumns: ["id"])
        case .deleteSync: try await store.deleteSync(table: "t", where: all)
        }
    }
}

enum PostgresRedactionRow: String, CaseIterable, Sendable {
    case foreignError, storageError, inventoryError, cancellation

    var input: any Error {
        switch self {
        case .foreignError: SecretBearingDriverFailure()
        case .storageError: secretBearingStorageError
        case .inventoryError: InventorySnapshotError.rowLimitExceeded(table: "t_s3cretPW", limit: 3)
        case .cancellation: CancellationError()
        }
    }

    func matches(_ output: any Error) -> Bool {
        switch self {
        case .foreignError:
            (output as? StorageError)
                == .backendError(underlying: "connect to [REDACTED] failed: password [REDACTED] rejected")
        case .storageError:
            (output as? StorageError) == .backendUnavailable(reason: "auth failed for moot_user:[REDACTED] at [REDACTED]")
        case .inventoryError:
            (output as? InventorySnapshotError) == .rowLimitExceeded(table: "t_[REDACTED]", limit: 3)
        case .cancellation:
            output is CancellationError
        }
    }
}
