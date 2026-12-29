// grant_store_error.rs — GrantStoreError, the grant store's decode and storage
// refusals, and its conversion from a PersistenceKit storage error.

use uuid::Uuid;

/// Errors from grant store row decoding.
///
/// Raised when a SQLite row cannot be decoded back into a `Grant`. Callers
/// MUST treat these as hard failures — no fabricated default is ever substituted.
///
/// Security posture: `CorruptIssuedAt` is separate because an epoch-0
/// `issued_at` silently corrupts lifetime arithmetic. The store must never
/// substitute epoch-0 for an unparseable date.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GrantStoreError {
    /// A required column could not be decoded. The string carries the
    /// column name and raw stored value for diagnosis.
    CorruptRow(String),
    /// The `issued_at` column could not be parsed as an ISO-8601 date.
    /// `stored_text` is the raw string for diagnosis.
    ///
    /// Throwing this error rather than falling back to epoch-0 is
    /// mandatory: an epoch-0 issue date would corrupt lifetime-window
    /// arithmetic (DecayWindow expiry computed from 1970; Until baseline
    /// wrong).
    CorruptIssuedAt { stored_text: String },
    /// An underlying PersistenceKit storage error. Wraps the formatted error
    /// string so the grant surface does not need to import StorageError.
    StorageFailure(String),
    /// `revoke` was given a revocation time that is not ISO-8601 text the
    /// PersistenceKit codec reads (`timestamp::parse_iso8601`). Nothing is
    /// written.
    InvalidRevocationTime { text: String },
    /// The row's `column` (`scope_json` or `lifetime_json`) holds a wire form
    /// written before estate format 1.17: the synthesized Swift form
    /// (`{"until":{"_0":…}}`) or this port's form with a numeric `until`
    /// deadline, on an estate whose format stamp is below 1.17 (or absent or
    /// unreadable). The grant is refused, never read in the old form; the
    /// 1.16 → 1.17 grant wire-form hop that `mootx01 upgrade` runs converts
    /// it. `fix_it` is `legacy_wire_form_fix_it(column)`, which is
    /// the variant's whole display text.
    LegacyWireForm { column: String, fix_it: String },
    /// The same pre-1.17 wire form as `LegacyWireForm`, on an estate already
    /// stamped at format 1.17 or later. The 1.16 → 1.17 hop has run and left
    /// this row as it was (it could not convert it, or an older binary wrote
    /// it afterwards), so rerunning `mootx01 upgrade` does nothing. The grant
    /// stays refused, which fails closed (R-42); the estate owner re-issues
    /// it. `fix_it` is `unconverted_wire_form_fix_it(id, column)`, which
    /// names the grant.
    UnconvertedWireForm { id: Uuid, column: String, fix_it: String },
}

impl From<persistence_kit::error::StorageError> for GrantStoreError {
    fn from(e: persistence_kit::error::StorageError) -> Self {
        GrantStoreError::StorageFailure(e.to_string())
    }
}
