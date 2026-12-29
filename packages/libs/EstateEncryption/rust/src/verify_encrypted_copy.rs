//! Compares the plaintext original against the encrypted copy.

use crate::{MigrationError, MigrationResult, VerificationCounts, all_table_counts, assert_integrity, check_linked_engine, quoted_for_display, remove_database, schema_objects, table_counts_description, verification_counts};
use std::path::Path;

/// Each entry quoted for display (R-67), in the order given, joined by one space.
/// Used for the schema-object lists in a verification failure.
fn quoted_list(entries: &[&String]) -> String {
    entries
        .iter()
        .map(|entry| quoted_for_display(entry))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Compare the plaintext original against the encrypted copy. When any layer
/// fails, or a headline count cannot be read, the copy is deleted and an error
/// returned — the original is never touched by this function.
///
/// Before any layer runs, `check_linked_engine` refuses a linked SQLite below
/// `SQLITE_VERSION_FLOOR` or without a cipher. A refusal there reads neither file and
/// deletes nothing, so the copy is left exactly as it was.
///
/// The gate is four layers, checked in this order:
///   1. `PRAGMA integrity_check` on the encrypted copy.
///   2. Schema objects: each index, trigger and view as `type:name` from
///      `sqlite_master` (names starting `sqlite_` excluded), in type-then-name
///      order. The copy's list must equal the original's. This runs before any
///      row count, because a dropped index changes no count.
///   3. Every user table by name, with its TOTAL row count, enumerated from
///      `sqlite_master`. The copy's table-to-count map must equal the original's.
///   4. The four headline counts. A mismatch, or a read error on either count,
///      deletes the copy and returns an error, which gates the swap; on success
///      the copy's counts are returned.
///
/// Names in the failure text are quoted and escaped for display (R-67): each
/// schema entry, and each table name in the count description. The schema lists
/// keep source order and are space-joined.
pub fn verify_encrypted_copy(
    original: &Path,
    encrypted_copy: &Path,
    key: &[u8],
) -> MigrationResult<VerificationCounts> {
    // The engine gate is the first statement: verification opens the copy, so a bad
    // engine must refuse before the copy is read, or deleted on a condemned verdict.
    check_linked_engine()?;
    let layered = (|| -> MigrationResult<()> {
        assert_integrity(encrypted_copy, Some(key))?;
        // Schema objects first: a dropped index is invisible to every row-count
        // comparison below it.
        let source_schema = schema_objects(original, None)?;
        let copy_schema = schema_objects(encrypted_copy, Some(key))?;
        if source_schema != copy_schema {
            let missing: Vec<&String> =
                source_schema.iter().filter(|o| !copy_schema.contains(o)).collect();
            let extra: Vec<&String> =
                copy_schema.iter().filter(|o| !source_schema.contains(o)).collect();
            return Err(MigrationError::VerificationFailed {
                source: format!(
                    "{} schema objects{}",
                    source_schema.len(),
                    if missing.is_empty() { String::new() }
                    else { format!("; missing from copy: {}", quoted_list(&missing)) }
                ),
                copy: format!(
                    "{} schema objects{}",
                    copy_schema.len(),
                    if extra.is_empty() { String::new() }
                    else { format!("; not in source: {}", quoted_list(&extra)) }
                ),
            });
        }
        let source_tables = all_table_counts(original, None)?;
        let copy_tables = all_table_counts(encrypted_copy, Some(key))?;
        if source_tables != copy_tables {
            return Err(MigrationError::VerificationFailed {
                source: table_counts_description(&source_tables, &copy_tables),
                copy: table_counts_description(&copy_tables, &source_tables),
            });
        }
        Ok(())
    })();
    if let Err(e) = layered {
        // Any failed layer condemns the copy: never leave a ciphertext file
        // that failed verification where a retry could adopt it.
        remove_database(encrypted_copy);
        return Err(e);
    }
    // Layer 4 reads both headline counts. A read error condemns the copy the same way
    // a mismatch does, so the copy is removed before the error returns.
    let counts = verification_counts(original, None).and_then(|source| {
        verification_counts(encrypted_copy, Some(key)).map(|copy| (source, copy))
    });
    let (source, copy) = match counts {
        Ok(pair) => pair,
        Err(e) => {
            remove_database(encrypted_copy);
            return Err(e);
        }
    };
    if source != copy {
        remove_database(encrypted_copy);
        return Err(MigrationError::VerificationFailed {
            source: source.to_string(),
            copy: copy.to_string(),
        });
    }
    Ok(copy)
}
