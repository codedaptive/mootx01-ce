import EstateEncryption
import Foundation
import Testing

private typealias Migrator = EstateEncryptionMigrator

/// A plaintext estate at `dir/source.sqlite` holding the four gated tables. `rows` gives the row
/// count of drawers, kg_facts, tunnels and recall_trace in that order. The fixture is checked by
/// the library's own classifier, so a refusal in a test can only come from the key, never from an
/// unreadable source.
public func plaintextSource(in dir: URL, rows: [Int] = [3, 1, 4, 1]) throws -> URL {
    let path = dir.appendingPathComponent("source.sqlite")
    try writePlaintext(at: path, sql: gatedTablesSQL(rows: rows))
    try #require(
        Migrator.detectEstateFileState(at: path) == .plaintext,
        "the source fixture must classify as plaintext")
    return path
}
