import EstateEncryption
import Foundation
import Testing

private typealias Migrator = EstateEncryptionMigrator

/// A ciphertext estate at `dir/estate.sqlite`, made by the library's own export from a plaintext
/// source holding `rows`, under `validKey`. The verify tests open it with the key.
public func ciphertextEstate(in dir: URL, rows: [Int] = [7, 3, 5, 11]) throws -> URL {
    let source = try plaintextSource(in: dir, rows: rows)
    let estate = dir.appendingPathComponent("estate.sqlite")
    try Migrator.exportEncryptedCopy(from: source, to: estate, key: validKey)
    try #require(
        Migrator.detectEstateFileState(at: estate) == .ciphertext,
        "the estate fixture must classify as ciphertext")
    return estate
}
