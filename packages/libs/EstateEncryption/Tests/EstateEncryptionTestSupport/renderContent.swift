// renderContent.swift
//
// Shared by the encrypted-format fixture generator and gate.

import Foundation
import SQLCipher
import Testing

/// Renders the content check for an open connection, as the fixture README defines it. For each
/// query: the query line as written, then one line per row with two spaces in front. Lines are
/// joined with `\n`, and the whole ends with one `\n`. Each query returns one TEXT column built
/// with `quote()`, so the storage class is part of the text.
public func renderContent(db: OpaquePointer, queries: [String]) throws -> String {
    var lines: [String] = []
    for query in queries {
        lines.append(query)
        var statement: OpaquePointer?
        try #require(
            sqlite3_prepare_v2(db, query, -1, &statement, nil) == SQLITE_OK,
            "the content query did not prepare: \(query)")
        defer { sqlite3_finalize(statement) }
        var status = sqlite3_step(statement)
        while status == SQLITE_ROW {
            // Text is read before its byte count, as SQLite requires for text columns.
            let text = sqlite3_column_text(statement, 0)
            let count = Int(sqlite3_column_bytes(statement, 0))
            let value = String(decoding: UnsafeRawBufferPointer(start: text, count: count), as: UTF8.self)
            lines.append("  " + value)
            status = sqlite3_step(statement)
        }
        try #require(status == SQLITE_DONE, "the content query failed part way: \(query)")
    }
    return lines.joined(separator: "\n") + "\n"
}
