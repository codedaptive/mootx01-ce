//! `validate_sql_identifier`: THE one SQL identifier rule (SPEC I-21).

use super::{StorageError, StorageResult};

/// Validate a caller-supplied SQL identifier (a table or column name).
///
/// THE one identifier rule (SPEC I-21, R-85), stated once: the name is
/// non-empty; its first Unicode scalar is in `[A-Za-z_]`; every further
/// scalar is in `[A-Za-z0-9_]`. Every table, column and index name a schema
/// declares passes this function at registration
/// (`SchemaDeclaration::validate_table_names`), before any DDL runs. The row,
/// predicate and dataset sites validate again at the point of use: the table
/// name and every column name they interpolate, because their arguments come
/// from callers and not from a registered declaration. No other copy of the
/// rule exists.
///
/// Why validation, when `quote_identifier` already doubles `"`: quoting makes
/// a name safe to embed, but it does not make the name a name this kit can
/// reason about. A name with a `"`, a NUL, a combining mark after a quote, or
/// a `;` survives quoting yet is carried verbatim into derived names
/// (`trg_<table>_*` triggers), into layout hashing, and into
/// every tool that prints or re-parses the schema. Refusing it at the door
/// keeps all of those on one simple alphabet, and means a quoting bug in any
/// one site cannot become an injection.
///
/// Why ASCII only: `char::is_ascii_alphabetic` and `is_ascii_alphanumeric`
/// are used, never Unicode `is_alphabetic`. Full-width `a` (U+FF41) and
/// accented letters are letters to Unicode but are distinct byte sequences
/// to SQLite and PostgreSQL, fold differently under their case-insensitive
/// identifier rules, and would let two names that look identical address two
/// different tables. The rule walks Unicode scalars (`chars`), so a quote
/// followed by a combining mark is seen as the quote it is.
///
/// Returns `InvalidIdentifier` carrying `name` unchanged, so the error can be
/// shown to the operator byte for byte.
pub fn validate_sql_identifier(name: &str) -> StorageResult<()> {
    let mut chars = name.chars();
    match chars.next() {
        None => return Err(StorageError::InvalidIdentifier { name: name.to_string() }),
        Some(c) if !c.is_ascii_alphabetic() && c != '_' => {
            return Err(StorageError::InvalidIdentifier { name: name.to_string() });
        }
        _ => {}
    }
    for c in chars {
        if !c.is_ascii_alphanumeric() && c != '_' {
            return Err(StorageError::InvalidIdentifier { name: name.to_string() });
        }
    }
    Ok(())
}
