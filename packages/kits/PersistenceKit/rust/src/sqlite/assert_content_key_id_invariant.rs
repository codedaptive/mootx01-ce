//! The check that sealed content and its key id travel together.

use super::*;

/// Structural enforcement of the content/keyID invariant.
///
/// On an encrypting estate (mode 2/3), a content-bearing row must be stored
/// as ciphertext (.blob). `encrypted_for_write` produces exactly that. A
/// `.text` value in a protected column reaching the write boundary means the
/// encryption seam did not run; persisting it would leave plaintext at rest.
///
/// The guard is the structural safety net beneath the seam, not a substitute
/// for it. A write that ran `encrypted_for_write` arrives already sealed, so
/// the guard is a no-op for it; the guard fires only for a path that reached
/// the write boundary without sealing.
///
/// `table` selects which columns the guard covers. It is not decoration
/// on the error message: a table with no protected columns cannot violate
/// the invariant, and firing on one would reject legitimate writes to
/// tables that merely reuse a protected column's name — `kg_facts.subject`
/// being the case that forced the filter.
///
/// Mode 1 (Plaintext) returns immediately: the guard is a no-op and the
/// path does no crypto work.
pub(crate) fn assert_content_key_id_invariant(
    values: &BTreeMap<String, TypedValue>,
    table: &str,
    config: &EstateEncryptionConfig,
) -> StorageResult<()> {
    // The invariant only applies to RowEncryption, where content must be sealed
    // (.blob) under a keyID. Plaintext writes plaintext; FullDatabase stores
    // plaintext within a whole-file-encrypted database. Both skip the guard.
    if !config.uses_row_crypto() {
        return Ok(());
    }
    // Only fire if the row carries non-empty text in one of THIS table's
    // protected columns — .blob is already encrypted, .null / absent is
    // not a protected-text row, and empty text is the erasure-scrub
    // exemption. A table with no protected columns cannot violate
    // the invariant, so the loop is empty and the guard returns Ok.
    let violating = protected_cols_for_table(table).iter().find(|column| {
        matches!(values.get(**column), Some(TypedValue::Text(t)) if !t.is_empty())
    });
    if let Some(violating) = violating {
        // The test is on the VALUE'S TYPE, never on the presence of a sibling
        // keyID. Ciphertext is `Blob`, so non-empty `Text` in a protected
        // column IS the unencrypted write — an accompanying keyID proves
        // nothing about it. That pairing is exactly what a decrypt-then-copy
        // path produces: `decrypted_for_read` hands back plaintext while
        // retaining the source row's keyID, and a snapshot replication writes
        // the pair straight through. Treating the keyID as proof of ciphertext
        // is what let plaintext reach an encrypting estate's disk with no
        // attacker involved.
        return Err(StorageError::ConstraintViolation {
            detail: format!(
                "content/keyID invariant: table '{}' on an encrypting estate received \
                 plaintext '{}'; ciphertext is stored as a blob, so text in a \
                 protected column means the encryption seam did not run",
                table, violating
            ),
        });
    }
    Ok(())
}
