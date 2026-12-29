/// Errors returned by LocusKit operations.
///
/// The variants and their payload types match the other port's declaration,
/// except two Rust-only cases: `CanonicalPayloadNeedsUpgrade` (the payload
/// encoding it reports exists only in the Rust port) and `Storage` (Swift's
/// untyped `throws` passes a `StorageError` through without a case).
///
/// `DisciplineViolation` carries `from` and `to` as `i64` State raw values
/// rather than typed `State` cases, so the error type does not depend on the
/// adjectives module. Callers that need the typed cases convert via
/// `State::try_from(from)`. The `i64` width matches Swift's `Int`.
#[derive(Debug, PartialEq)]
pub enum LocusKitError {
    /// The store cannot serve the call for a cause other than a failed
    /// storage call: a store with no storage attached, a poisoned lock, a
    /// backend that does not implement the call, or a LocusKit transaction
    /// block that produced no result. The message names the cause.
    DatabaseUnavailable(String),

    /// A PersistenceKit storage call failed, carried unchanged so the caller reads
    /// its case: `PoolExhausted` is contention, `BackendUnavailable` is unavailable,
    /// and `TransactionConflict` is a storage conflict. A verb returning this type
    /// never reports a gate refusal as `Storage`: it is `InvalidContent` or
    /// `DisciplineViolation`. Swift has no case: its untyped `throws` passes the
    /// `StorageError` itself through; this is the Rust form of the same behaviour.
    Storage(persistence_kit::StorageError),
    MigrationRequired { stored: i64, required: i64 },

    /// No drawer exists for the supplied identifier.
    DrawerNotFound { id: String },

    /// No tunnel exists for the supplied identifier.
    TunnelNotFound { id: String },

    /// No diary entry exists for the supplied identifier.
    DiaryEntryNotFound { id: String },

    /// No recall trace item exists for the supplied identifier.
    /// Thrown by `DrawerStore::mark_recall_trace_used` when the target row
    /// is absent — callers can treat this as a stale reward signal.
    RecallTraceItemNotFound { id: String },

    /// A SQLite call returned a non-OK result code. The associated
    /// string is the message produced by `sqlite3_errmsg`.
    SqliteError(String),

    /// Schema version on disk is newer than this build expects.
    /// Reserved for the migration workflow; no current code path throws
    /// this case, but it is part of the conformance surface.
    /// Carried as `i64` to match Swift's `Int` (64-bit on Apple Silicon).
    SchemaTooNew { found: i64, expected: i64 },

    /// Drawer, tunnel, or diary content failed validation. The
    /// associated message names the rule that was violated (for
    /// example, "wing must not be empty"). The message is the
    /// contract — tests assert on it.
    InvalidContent(String),

    /// A supersession whose predecessor flip the state gate refuses
    /// (capture cascade or fold-in), a `revive` the guard refuses, a
    /// forbidden bitmap combination refused by the standalone
    /// `forbidden_combination_validator` (I-3), an expunge of a drawer that
    /// was ever accepted (S-3), or an illegal transition refused by
    /// `drawer_state_validator::validate` (§ 6.2). The associated values
    /// name the rule that was violated so callers can log precisely.
    /// A direct `mutate` / `mutate_state` the state gate refuses is
    /// `InvalidContent("state mutation rejected by gate: …")`, not this.
    ///
    /// `from` and `to` are `State` raw values as `i64`. Callers that
    /// need the typed cases convert via `State::try_from(value)`.
    DisciplineViolation { from: i64, to: i64, reason: String },

    /// A stored TEXT value in a required column could not be parsed
    /// to its declared type (UUID or ISO 8601 timestamp). Shares its shape with
    /// `StorageError::CorruptStoredValue` in PersistenceKit.
    /// Returned instead of silently substituting a default
    /// (new random UUID, epoch-0 date) so callers know their stored
    /// data is corrupt and cannot be trusted.
    ///
    /// `table`: LocusKit table name (e.g. "drawers").
    /// `column`: the column whose stored text was unparseable.
    /// `stored_text`: the raw string that failed to parse, reproduced
    /// verbatim for log diagnosis.
    CorruptStoredValue {
        table: String,
        column: String,
        stored_text: String,
    },

    /// A verb call targets a feature this build does not implement. The
    /// associated message names the feature so callers can distinguish
    /// clearly between "not found" (data missing) and "not supported"
    /// (code missing). Returned instead of silently producing a sentinel or
    /// stub result: fail-loud unsupported is required when the producing
    /// data does not exist.
    NotSupported(String),

    /// A dataset handle exists for `dataset_id` but its belief state is
    /// in cluster B (Withdrawn, Superseded, Decayed, or Expired) — the
    /// dataset is no longer actively believed. The backing table is NOT
    /// dropped by withdrawal; it persists until the handle is erased via
    /// GLK `expunge`. Returned by `Estate::resolve_active_dataset_handle`.
    WithdrawnDatasetHandle { dataset_id: uuid::Uuid },

    /// The tunnel's lifecycle has moved beyond `Proposed` since the caller's
    /// last read — a stale model-review write was rejected. The user's lifecycle
    /// decision (accept or withdraw via `respond_to_tunnel`) prevails.
    /// Returned by `DrawerStore::stamp_tunnel_review` when the tunnel is no
    /// longer `Proposed` at write time. Callers treat this as a no-op: the vote
    /// arrived after the user settled the question.
    TunnelNoLongerProposed { id: String },
    /// A `kg_fact_canonical_values` row holds the earlier Rust payload
    /// encoding (snake_case keys) and `mootx01 upgrade` converts it; the
    /// message says so. The message is fixed text with no stored value, since
    /// fact ids can come from a synced peer. Built by
    /// `LocusKitError::unconverted_canonical_payload`. The text matches the
    /// Swift port's message, so both ports report the same string.
    CanonicalPayloadNeedsUpgrade(String),

    /// The estate's hybrid logical clock cannot draw another stamp: its
    /// last stamp has no successor (physical time and counter both at their
    /// maximum, `HLCError::CounterExhausted`). The write that
    /// needed the stamp is refused with nothing written, since a repeated or
    /// made-up stamp would break the clock's ordering guarantee.
    HlcCounterExhausted,
}
