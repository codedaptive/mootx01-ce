// KitIDValidationTests.swift
//
// The kit ID rule (S-115) on the shared registration validator. Every
// registration path calls `SchemaDeclaration.validateTableNames()` before any SQL
// or state, so the kit ID refusal is pinned here as the constraintViolation that
// call raises. The SQL identifier walk runs first (I-21): a combined invalid table
// name is reported by name. The backend suites pin the same rule at each
// registration and rename entry.
//
// A kit ID is valid when it is non-empty and every byte is printable ASCII, 0x21
// through 0x7E inclusive. Nothing is normalised or trimmed. These vectors are
// shared with the Rust port, byte for byte, including leading and trailing spaces.

import PersistenceKit
import Testing

/// Kit IDs the rule refuses: empty, decomposed and precomposed non-ASCII spellings,
/// embedded/leading/trailing spaces, control bytes 0x00, 0x1F and 0x7F, and non-ASCII scalars.
private let kitIDInvalidVectors = [
    "", "cafe\u{0301}", "caf\u{00e9}", "has space", "\u{0000}", "\u{001f}", "\u{007f}", "\u{03bb}", "\u{1f680}",
    " PlainKit", "PlainKit ",
]

/// Kit IDs the rule accepts: an ordinary ID, both inclusive boundaries (`!` at 0x21
/// and `~` at 0x7E), the punctuation set, and every printable byte in one ID.
private let kitIDValidVectors = [
    "PlainKit", "!", "~", "!kit:.-_/~'\"[]",
    String(decoding: Array(UInt8(0x21)...UInt8(0x7E)), as: UTF8.self),
]

@Suite("Kit ID validation")
struct KitIDValidationTests {

    /// A one-column table with the supplied name, including invalid-name cases.
    private func table(_ name: String) -> TableDeclaration {
        TableDeclaration(name: name, columns: [.text("id")], primaryKey: ["id"])
    }

    /// A version-1 declaration of `tables` under `kitID`.
    private func schema(kitID: String, tables: [TableDeclaration]) -> SchemaDeclaration {
        SchemaDeclaration(kitID: kitID, version: 1, tables: tables)
    }

    /// Each invalid kit ID is refused with constraintViolation, on an otherwise valid declaration.
    @Test("S-115: an invalid kit ID is refused with constraintViolation", arguments: kitIDInvalidVectors)
    func kitIDInvalidVectorsRejected(_ kitID: String) {
        do {
            try schema(kitID: kitID, tables: [table("t_ok")]).validateTableNames()
            Issue.record("the registration validator accepted kit ID \(Array(kitID.utf8))")
        } catch StorageError.constraintViolation(detail: _) {
        } catch {
            Issue.record("expected constraintViolation for kit ID \(Array(kitID.utf8)), got \(error)")
        }
    }

    /// Printable ASCII kit IDs pass, both boundaries and the punctuation set included.
    @Test("S-115: a printable ASCII kit ID is accepted", arguments: kitIDValidVectors)
    func kitIDPrintableASCIIVectorsAccepted(_ kitID: String) throws {
        try schema(kitID: kitID, tables: [table("t_ok")]).validateTableNames()
    }

    /// A table name the SQL walk refuses is reported by name, ahead of an invalid kit ID.
    @Test("S-115: an SQL identifier failure is reported before the kit ID", arguments: kitIDInvalidVectors)
    func kitIDSQLIdentifierFailurePrecedesInvalidID(_ kitID: String) {
        do {
            try schema(kitID: kitID, tables: [table("a\"b")]).validateTableNames()
            Issue.record("the table name a\"b was accepted under kit ID \(Array(kitID.utf8))")
        } catch StorageError.invalidIdentifier(let name) {
            #expect(Array(name.utf8) == Array("a\"b".utf8), "reported \(Array(name.utf8)), expected a\"b")
        } catch {
            Issue.record("expected invalidIdentifier(name: a\"b), got \(error)")
        }
    }
}
