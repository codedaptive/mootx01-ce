// rowCryptoProtectedColumnsByTable.swift

import Foundation

// MARK: - The (table, column) pairs of the shared write/read seam
//
// Per-row content-column crypto wires in at the column-aware backend layer
// where rows are `[String: TypedValue]` and the protected columns are
// reachable by name.
//
// Interception is by (table, column) PAIR, never by column name alone. The
// protected names are not unique across the schema: `kg_facts` declares its
// own `subject` column (LocusKitSchema.swift), the subject term of an S-P-O
// knowledge-graph triple. Sealing that by name would break two things at
// once — `kg_facts` has no `keyID` column, so stamping one produces an
// INSERT naming a column that does not exist, and `subject` there is an
// indexed lookup key, so encrypting it under a fresh nonce per write would
// make `idx_kg_facts_subject` index ciphertext that never matches an
// equality probe. The table filter is what keeps protection targeted at the
// rows that need it.
//
// Which (table, column) pairs are intercepted, and the rule that decides
// whether a newly added table joins them, is stated once on
// `rowCryptoProtectedColumnsByTable` below. That declaration is the
// authority; do not restate the membership rule here.
//
// Both the SQLite and PostgreSQL backends call the seam functions
// (encryptedForWrite, decryptedForRead and their siblings), which is
// what keeps their stored envelopes byte-compatible.

/// The protected text columns, keyed by table.
///
/// ## The inclusion rule — apply it to every table you add to the schema
///
/// A table belongs in this map when BOTH of the following hold. Neither
/// alone is enough, and the second is the one that is easy to miss.
///
/// 1. **It declares a column that holds content, or text DERIVED from
///    content.** Per PERSISTENCEKIT_SPEC §5, row-crypto protected columns, a representation carries
///    the same row-level protection class as the content it renders — a
///    subject summarises the body it was generated from, so leaving it
///    plaintext on an encrypting estate discloses the substance of a sealed
///    row. A column that records only *how* or *when* a value was produced is
///    not content-derived and stays plaintext: `subject_pipeline_version`,
///    `subject_at`. Nor are the `content_hash` / `content_fingerprint`
///    digests, which are computed over
///    content rather than carrying it, and which index and deduplication
///    read directly.
///
/// 2. **It declares a `keyID` column.** `encryptedForWrite` stamps `keyID`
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
///   triple, not content-derived — on a table with no `keyID`, and indexes it
///   for equality (`idx_kg_facts_subject`). Sealing it under a fresh nonce per
///   write would make that index match nothing.
/// - Dataset tables (`ds_<uuid>`) take their column names from the caller, so
///   a dataset may legitimately carry a column named `content`. They have no
///   `keyID` column and cannot be enumerated at compile time. Note this is a
///   boundary, not protection: such a column is written in the clear on an
///   encrypting estate. Dataset tables sit wholly outside Mode 2 whatever
///   their columns are named.
///
/// That list is NOT an inventory of every content-bearing column in the
/// estate. `corpus_documents.text` and `.dense_text` hold document body text
/// on the same physical database, written through this same seam, and are
/// content-derived by rule 1 — but the table declares no `keyID`, so rule 2
/// excludes it and the text is at rest in the clear. That is an accepted
/// residual while nothing selects Mode 2 (PERSISTENCEKIT_SPEC B-12b, residuals).
/// Do not read "maximal" as "everything content-bearing is
/// either sealed or deliberately spared".
///
/// A table absent from this map is not intercepted in either direction — its
/// values pass through untouched and it never receives a keyID stamp. That
/// absence is load-bearing: it is what keeps both shapes above byte-identical
/// to a pre-seam write.
///
/// Order within a table's list is meaningful only for determinism of
/// iteration; each present column is sealed independently under the same
/// row key.
///
/// Visible at `package` scope so the coverage tests can iterate the map
/// itself rather than restate its contents — a test that restates the map
/// cannot fail when the map gains a wrong entry.
package let rowCryptoProtectedColumnsByTable: [String: [String]] = [
    "drawers": ["content", "ssc_facts", "subject"],
    "estate_preferences": ["value"],
]
