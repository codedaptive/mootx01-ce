// RecordFiledDateTests fixtures shared by the split files of the suite declared in RecordFiledDateTests.swift.

import CorpusKitProviders
import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import QueueKit
import SQLite3
import SubstrateTypes
import SynapseKit
import Testing
@testable import CorpusKit

extension RecordFiledDateTests {
    /// The two instants the gates use. The record's filed date is `fileMillis`,
    /// the write instant that re-embeds it is `writeMillis`.
    enum FiledInstant {
        static let fileMillis: Int64 = 1_000_000
        static let writeMillis: Int64 = 9_000_000_000

        static var file: Date { date(fileMillis) }
        static var write: Date { date(writeMillis) }

        static func date(_ millis: Int64) -> Date {
            Date(timeIntervalSince1970: Double(millis) / 1000)
        }
    }

    /// Epoch milliseconds of a `Date`, the unit the stores keep.
    static func storedMillis(_ date: Date) -> Int64 {
        Int64((date.timeIntervalSince1970 * 1000).rounded())
    }

    /// Failures of the test's own reads. They fail the test; they never skip a row.
    enum FiledDateReadError: Error {
        case undecodableRow(table: String)
        case leaseHeld
    }

    /// One `vectors` row, read back as the fields the gates assert on.
    struct FiledVectorRow: CustomStringConvertible {
        let itemID: String
        let modelID: String
        let vectorIndex: Int64
        let filedAtMillis: Int64

        var description: String {
            "\(itemID) \(modelID) lane \(vectorIndex) filed_at=\(filedAtMillis)"
        }
    }

    /// Every `vectors` row across generations and models, optionally for one item.
    /// A row whose columns do not decode throws; it is never skipped.
    static func filedVectorRows(_ storage: any Storage, itemID: String? = nil) async throws -> [FiledVectorRow] {
        let predicate = itemID.map {
            StoragePredicate.eq(Column(table: "vectors", name: "item_id"), .text($0))
        }
        let rows = try await storage.rowStore.query(
            table: "vectors", where: predicate, orderBy: [], limit: nil, offset: nil)
        return try rows.map { row in
            guard case let .text(item)? = row["item_id"],
                  case let .text(model)? = row["model_id"],
                  case let .int(lane)? = row["vector_index"],
                  case let .timestamp(filed)? = row["filed_at"] else {
                throw FiledDateReadError.undecodableRow(table: "vectors")
            }
            return FiledVectorRow(itemID: item, modelID: model, vectorIndex: lane,
                                  filedAtMillis: storedMillis(filed))
        }
    }

    /// The rows whose filed date is not `expected`. Empty means every row is filed there.
    static func misfiled(_ rows: [FiledVectorRow], expected: Int64) -> [FiledVectorRow] {
        rows.filter { $0.filedAtMillis != expected }
    }

    /// Holds the encode drain lease for the estate directory. The engine's mounted
    /// worker then stays on standby, because it cannot take the lease, and the one
    /// explicit drain pass the test calls is the only drain that runs. The lease
    /// heartbeat is infrastructure time; the test never reads it as a stamp.
    static func holdEncodeLease(in directory: URL) throws -> DrainLease {
        let lease = DrainLease(directory: directory, stream: "encode",
                               instanceToken: "record-filed-date-tests")
        guard lease.tryAcquire(now: Date().addingTimeInterval(3600)) else {
            throw FiledDateReadError.leaseHeld
        }
        return lease
    }

    /// `corpus_provider_counts.updated_at` for every provider generation, in epoch milliseconds.
    func countsUpdatedAtMillis(_ storage: any Storage) async throws -> [Int64] {
        let rows = try await storage.rowStore.query(
            table: "corpus_provider_counts", where: nil, orderBy: [], limit: nil, offset: nil)
        return try rows.map { row in
            guard case let .timestamp(updated)? = row["updated_at"] else {
                throw RecordFiledDateTests.FiledDateReadError.undecodableRow(table: "corpus_provider_counts")
            }
            return RecordFiledDateTests.storedMillis(updated)
        }
    }

    /// The `updated_at` column of one `corpus_provider_counts` row exactly as the
    /// SQLite file stores it (TEXT ISO8601), read through a read-only handle that
    /// bypasses the typed store. A `corpus_provider_counts` row is keyed by its
    /// model and version; no row, or a NULL, fails the read.
    func rawCountsUpdatedAt(_ url: URL, modelID: String, modelVersion: String) throws -> String {
        var db: OpaquePointer?
        let rc = try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READONLY, nil)
        defer { sqlite3_close(db) }
        guard rc == SQLITE_OK, let handle = db else {
            throw RecordFiledDateTests.FiledDateReadError.undecodableRow(table: "corpus_provider_counts (open rc \(rc))")
        }
        var stmt: OpaquePointer?
        let sql = "SELECT updated_at FROM corpus_provider_counts WHERE model_id = ?1 AND model_version = ?2"
        guard sqlite3_prepare_v2(handle, sql, -1, &stmt, nil) == SQLITE_OK else {
            throw RecordFiledDateTests.FiledDateReadError.undecodableRow(table: "corpus_provider_counts (\(String(cString: sqlite3_errmsg(handle))))")
        }
        defer { sqlite3_finalize(stmt) }
        // SQLITE_TRANSIENT: SQLite copies the bound text before the call returns.
        let transient = unsafeBitCast(-1, to: sqlite3_destructor_type.self)
        sqlite3_bind_text(stmt, 1, modelID, -1, transient)
        sqlite3_bind_text(stmt, 2, modelVersion, -1, transient)
        guard sqlite3_step(stmt) == SQLITE_ROW, let text = sqlite3_column_text(stmt, 0) else {
            throw RecordFiledDateTests.FiledDateReadError.undecodableRow(table: "corpus_provider_counts")
        }
        return String(cString: text)
    }

    /// `corpus_documents.created_at` of one document, in epoch milliseconds: the
    /// capture time the canonical store recorded for it.
    func documentCreatedAtMillis(_ storage: any Storage, id: String) async throws -> Int64 {
        let rows = try await storage.rowStore.query(
            table: "corpus_documents",
            where: .eq(Column(table: "corpus_documents", name: "content_id"), .text(id)),
            orderBy: [], limit: 1, offset: nil)
        guard case let .timestamp(created)? = rows.first?["created_at"] else {
            throw RecordFiledDateTests.FiledDateReadError.undecodableRow(table: "corpus_documents")
        }
        return RecordFiledDateTests.storedMillis(created)
    }
}
