//! The protected text columns, keyed by table.

use super::*;

/// The protected text columns, keyed by table.
///
/// # The inclusion rule — apply it to every table you add to the schema
///
/// A table belongs in this map when BOTH of the following hold. Neither
/// alone is enough, and the second is the one that is easy to miss.
///
/// 1. **It declares a column that holds content, or text DERIVED from
///    content.** Per PERSISTENCEKIT_SPEC §5, row-crypto protected columns, a representation carries
///    the same row-level protection class as the content it renders — a
///    subject summarises the body it was generated from, so leaving it
///    plaintext on an encrypting estate discloses the substance of a sealed
///    row. A column that records only *how* or *when* a value was produced
///    is not content-derived and stays plaintext:
///    `subject_pipeline_version`, `subject_at`. Nor are the
///    `content_hash` / `content_fingerprint`
///    digests, which are computed over content rather than carrying it, and
///    which index and deduplication read directly.
///
/// 2. **It declares a `keyID` column.** `encrypted_for_write` stamps `keyID`
///    on every row it seals, so listing a table that has no such column
///    produces a write naming a column that does not exist — the write fails
///    outright rather than degrading. A content-bearing table that cannot
///    carry `keyID` is therefore a schema question, not a map entry.
///
/// Two tables satisfy rule 2: `drawers`, and GeniusLocusKit's
/// `estate_preferences` (the estate preferences table, whose `value` column
/// holds user settings including the Jev judge's API key; a secret is content
/// for this rule's purpose). They are the only declarers of `keyID` in
/// either port. That makes this map *maximal*, not merely current — a further
/// entry becomes possible only once some other table gains a `keyID` column,
/// and whoever makes that schema change is the one who must come back here.
/// `estate_preferences.key` (the row name, its primary key and upsert
/// conflict column) and `updated_at` stay plaintext: they name and date a
/// setting without carrying it.
///
/// Two shapes are deliberately excluded under rule 2 and must stay excluded:
///
/// - `kg_facts` declares its own `subject` — the subject term of an S-P-O
///   triple, not content-derived — on a table with no `keyID`, and indexes
///   it for equality (`idx_kg_facts_subject`). Sealing it under a fresh
///   nonce per write would make that index match nothing.
/// - Dataset tables (`ds_<uuid>`) take their column names from the caller,
///   so a dataset may legitimately carry a column named `content`. They have
///   no `keyID` column and cannot be enumerated at compile time. Note this is
///   a boundary, not protection: such a column is written in the clear on an
///   encrypting estate. Dataset tables sit wholly outside Mode 2 whatever
///   their columns are named.
///
/// That list is NOT an inventory of every content-bearing column in the
/// estate. `corpus_documents.text` and `.dense_text` hold document body text
/// on the same physical database, written through this same seam, and are
/// content-derived by rule 1, but the table declares no `keyID`, so rule 2
/// excludes it and the text is at rest in the clear. That is an accepted
/// residual (R-63) while no configuration selects Mode 2; PERSISTENCEKIT_SPEC
/// carries it as a residual row. Do not read "maximal" as "everything
/// content-bearing is sealed".
///
/// Stored envelopes must stay byte-compatible across ports, so changing an entry
/// here changes what is sealed on disk.
///
/// Held as a slice rather than folded into the `match` in
/// `protected_cols_for_table` so the coverage tests can iterate the map
/// itself; a test that restates the map cannot fail when the map gains a
/// wrong entry.
pub(crate) const ROW_CRYPTO_PROTECTED_COLUMNS_BY_TABLE: &[(&str, &[&str])] =
    &[("drawers", &["content", "ssc_facts", "subject"]), ("estate_preferences", &["value"])];
