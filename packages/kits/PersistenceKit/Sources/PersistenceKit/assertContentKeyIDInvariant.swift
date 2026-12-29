// assertContentKeyIDInvariant.swift

import Foundation

/// Structural enforcement of the content/keyID invariant (FUP-D, E-1).
///
/// On an encrypting estate (Mode 2), a content-bearing row must be stored as
/// ciphertext. `encryptedForWrite` produces exactly that — `.blob` content
/// plus a non-empty keyID — so a correct encrypting write passes this guard
/// untouched. A `.text` value in a protected column reaching the write
/// boundary means the encryption seam did not run (a migration, or a new
/// store method that skipped it); persisting it would leave plaintext at
/// rest. Refuse the write rather than let convention be the only safeguard.
/// Mode 1 (plaintext) and Mode 3 (FullDatabase) return immediately, so the
/// path is byte-identical to before this guard existed.
///
/// `table` selects which columns the guard covers. It is not decoration on
/// the error message: a table with no protected columns cannot violate the
/// invariant, and firing on one would reject legitimate writes to tables
/// that merely reuse a protected column's name — `kg_facts.subject` being
/// the case that forced the filter.
package func assertContentKeyIDInvariant(
    _ values: [String: TypedValue],
    table: String,
    config: EstateEncryptionConfig
) throws {
    guard config.usesRowCrypto else { return }
    // The guard covers exactly the columns protected for THIS table.
    // Exempt empty-string text (#76): expunge/zeroization writes
    // content = "" to erase the blob — there is nothing to encrypt.
    // Only non-empty plaintext without a keyID is the invariant violation.
    let plaintextColumn = rowCryptoProtectedColumns(for: table).first { column in
        if case .text(let text)? = values[column], !text.isEmpty { return true }
        return false
    }
    guard let violating = plaintextColumn else { return }
    // The test is on the VALUE'S TYPE, never on the presence of a sibling
    // keyID. Ciphertext is `.blob`, so non-empty `.text` in a protected column
    // IS the unencrypted write — an accompanying keyID proves nothing about
    // it. That pairing is exactly what a decrypt-then-copy path produces:
    // `decryptedForRead` hands back plaintext while retaining the source row's
    // keyID, and a snapshot replication writes the pair straight through.
    // Treating the keyID as proof of ciphertext is what let plaintext reach an
    // encrypting estate's disk with no attacker involved.
    throw StorageError.constraintViolation(detail:
        "content/keyID invariant: table '\(table)' on an encrypting estate received plaintext '\(violating)'; ciphertext is stored as a blob, so text in a protected column means the encryption seam did not run")
}
