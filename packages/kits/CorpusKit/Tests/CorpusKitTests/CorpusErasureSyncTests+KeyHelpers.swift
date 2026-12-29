// Past 150 lines: the erasure-key helpers for CorpusErasureSyncTests's tests; one file keeps the helpers its tests share.

import ConvergenceKit
import ConvergenceKitFederation
import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SQLite3
import SubstrateTypes
import Testing

@testable import CorpusKit

extension CorpusErasureSyncTests {
    /// The stored source of a corrupt row occupying the requested erasure key.
    enum OccupiedKeyCorruption: String, Sendable, CaseIterable, CustomTestStringConvertible {
        /// A text source T: otherwise well-typed columns under S's mismatched key.
        case foreignText
        /// An integer `source_id`: not text, so no same-source read reaches it.
        case nonTextSource
        var testDescription: String { rawValue }
    }

    /// The value `body` returns, or the error it throws.
    func outcome<T>(_ body: () async throws -> T) async -> (value: T?, error: (any Error)?) {
        do {
            return (try await body(), nil)
        } catch {
            return (nil, error)
        }
    }

    /// The braced, simple (hyphens removed) and `urn:uuid:` spellings of a
    /// canonical UUID string, each in upper and lower case.
    static func nonCanonicalSpellings(of canonical: String) -> [String] {
        let forms = ["{\(canonical)}", canonical.replacingOccurrences(of: "-", with: ""), "urn:uuid:\(canonical)"]
        return forms.flatMap { [$0.uppercased(), $0.lowercased()] }
    }

    /// Stored erasure corruption is operational, not a malformed inbound record
    /// that a replay engine may discard permanently.
    func isDecodingFailure(_ error: (any Error)?) -> Bool {
        if case .backendUnavailable? = error as? StorageError { return true }
        return false
    }

    // MARK: - K1 and K2 helpers

    /// A UUID whose canonical text has hex letters in every group, so its
    /// mixed-case spelling differs from both its upper- and lower-case ones.
    func letteredID(_ n: Int) -> UUID {
        UUID(uuidString: String(format: "ABCDEF00-ABCD-4BCD-8DEF-ABCD%08lX", n))!
    }

    /// `text` with its letters alternating upper and lower case, upper first.
    static func mixedCase(_ text: String) -> String {
        var upper = true
        var out = ""
        for character in text {
            guard character.isLetter else {
                out.append(character)
                continue
            }
            out += upper ? character.uppercased() : character.lowercased()
            upper.toggle()
        }
        return out
    }

    /// Chunk rows keyed by their UUID, for a before/after comparison that does
    /// not depend on read order.
    func byKey(_ rows: [StorageRow]) -> [UUID: [String: TypedValue]] {
        var keyed: [UUID: [String: TypedValue]] = [:]
        for row in rows {
            if let id = rowUUID(row["id"]) { keyed[id] = row.values }
        }
        return keyed
    }

    /// A failure on a raw SQLite connection, with SQLite's message.
    struct RawSQLiteFailure: Error, CustomStringConvertible {
        let description: String
    }

    /// Run `body` on a second read-write connection to the estate file at `url`.
    /// Raw access is needed because PersistenceKit's reads parse a UUID column's
    /// text in any case (so they cannot show which spelling is stored) and its
    /// surface has no trigger DDL (K2).
    func withRawHandle<T>(_ url: URL, _ body: (OpaquePointer) throws -> T) throws -> T {
        var db: OpaquePointer?
        let rc = try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READWRITE, nil)
        // sqlite3_close accepts nil, so the handle is closed even when the open failed.
        defer { sqlite3_close(db) }
        guard rc == SQLITE_OK, let handle = db else {
            throw RawSQLiteFailure(description: "sqlite3_open_v2 returned \(rc)")
        }
        sqlite3_busy_timeout(handle, 5_000)
        return try body(handle)
    }

    /// Execute `sql` on a raw connection to the estate file at `url`.
    func rawExecute(_ url: URL, _ sql: String) throws {
        try withRawHandle(url) { db in
            guard sqlite3_exec(db, sql, nil, nil, nil) == SQLITE_OK else {
                throw RawSQLiteFailure(description: String(cString: sqlite3_errmsg(db)))
            }
        }
    }

    /// One `chunks` row as SQLite stores it: the `id` text as written, the
    /// text, and the content hash bytes (nil for SQL NULL).
    struct RawChunk {
        let id: String
        let text: String?
        let contentHash: Data?
    }

    /// The stored `chunks` rows of `source`, read on a raw connection.
    func rawChunks(_ url: URL, source: String) throws -> [RawChunk] {
        try withRawHandle(url) { db in
            var stmt: OpaquePointer?
            guard sqlite3_prepare_v2(db, "SELECT id, text, content_hash FROM chunks WHERE source_id = ?",
                                     -1, &stmt, nil) == SQLITE_OK else {
                throw RawSQLiteFailure(description: String(cString: sqlite3_errmsg(db)))
            }
            defer { sqlite3_finalize(stmt) }
            let transient = unsafeBitCast(-1, to: sqlite3_destructor_type.self)
            sqlite3_bind_text(stmt, 1, source, -1, transient)
            var rows: [RawChunk] = []
            while true {
                let rc = sqlite3_step(stmt)
                if rc == SQLITE_DONE { break }
                guard rc == SQLITE_ROW else {
                    throw RawSQLiteFailure(description: String(cString: sqlite3_errmsg(db)))
                }
                var hash: Data?
                if sqlite3_column_type(stmt, 2) != SQLITE_NULL {
                    let count = Int(sqlite3_column_bytes(stmt, 2))
                    hash = sqlite3_column_blob(stmt, 2).map { Data(bytes: $0, count: count) } ?? Data()
                }
                rows.append(RawChunk(
                    id: sqlite3_column_text(stmt, 0).map { String(cString: $0) } ?? "",
                    text: sqlite3_column_text(stmt, 1).map { String(cString: $0) },
                    contentHash: hash))
            }
            return rows
        }
    }

    /// The stored `corpus_erasures` keys (the `id` text as written), read on a
    /// raw connection.
    func rawErasureIDs(_ url: URL) throws -> [String] {
        try withRawHandle(url) { db in
            var stmt: OpaquePointer?
            guard sqlite3_prepare_v2(db, "SELECT id FROM corpus_erasures", -1, &stmt, nil) == SQLITE_OK else {
                throw RawSQLiteFailure(description: String(cString: sqlite3_errmsg(db)))
            }
            defer { sqlite3_finalize(stmt) }
            var ids: [String] = []
            while true {
                let rc = sqlite3_step(stmt)
                if rc == SQLITE_DONE { break }
                guard rc == SQLITE_ROW else {
                    throw RawSQLiteFailure(description: String(cString: sqlite3_errmsg(db)))
                }
                ids.append(sqlite3_column_text(stmt, 0).map { String(cString: $0) } ?? "")
            }
            return ids
        }
    }
}
