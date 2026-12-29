/// Side table name for Federation row-grain sync HLC storage.
pub(super) const FED_SYNC_META_TABLE: &str = "_fed_sync_meta";

/// Side table name for Federation per-column HLC storage (fieldLevelLWW, B-8).
///
/// Schema: (table_name TEXT, primary_key TEXT, column_name TEXT,
///          col_hlc_wire BLOB, col_hlc INT [legacy, dead]);
/// PRIMARY KEY (table_name, primary_key, column_name).
///
/// One row per (table, row, column) triple. Populated by `write_fed_column_hlcs`
/// after every winning fieldLevelLWW column apply. Consulted by the inbound apply
/// path to determine which columns from the incoming record win over local state.
///
/// The `col_hlc_wire` column holds `HLC.wire_bytes()`, the full-width encoding.
/// Comparisons read `col_hlc_wire` only. Comparing a truncated local value
/// against the lossless incoming HLC in `field_lww_merge` would let the
/// last-arriving column edit win regardless of true HLC order; see
/// `read_fed_column_hlcs` and `write_fed_column_hlcs`.
/// `col_hlc` is a legacy column: retained under the additive-only migration
/// policy, no longer read, and always 0 on new writes.
pub(super) const FED_SYNC_META_COLS_TABLE: &str = "_fed_sync_meta_cols";

/// Side table name for Federation pending-skew queue.
///
/// Holds future-schema records (sender schema_version > local manifest) that
/// cannot be applied immediately. On enable(), records whose schema_version
/// equals the newly-active manifest version are replayed through apply_record.
///
/// Schema:
///   id             UUID    — primary key assigned at enqueue time.
///   table_name     TEXT    — application table the record belongs to.
///   row_key        TEXT    — UUID as TEXT (PK of the application row).
///   schema_version INT     — schemaVersion from the wire record (sender's version).
///   received_at    TEXT    — ISO8601 wall-clock for oldest-eviction ordering.
///                            DATE storage is TEXT per schema invariants.
///   payload        BLOB    — JSON-encoded SyncRecord (full wire format).
pub(super) const FED_PENDING_SKEW_TABLE: &str = "_fed_pending_skew";

/// Side table name for the persistent estate Ed25519 identity (I-8).
/// One row per estate: key_id TEXT PK (fixed "local"), secret_key BLOB
/// (32 bytes, Ed25519 private key), public_key BLOB (32 bytes),
/// created_at TEXT (ISO8601 per schema invariants — never REAL).
/// At-rest posture: SQLCipher covers the estate file.
pub(super) const FED_IDENTITY_TABLE: &str = "_fed_identity";

/// Side table name for the Federation durable outbox.
/// Stores post-encoded SyncRecord payloads pending relay delivery.
/// Columns: id UUID PK, table_name TEXT, row_key TEXT, hlc_wire BLOB
/// (HLC::wire_bytes(), full-width; packed_hlc is retained as a dead legacy
/// column), payload BLOB (JSON SyncRecord), enqueued_at TEXT (ISO8601).
/// Entries are written at observe time and confirmed (deleted) after
/// successful relay.send_to; retained on transport failure for retry.
pub(super) const FED_OUTBOX_TABLE: &str = "_fed_outbox";

/// Side table name for the persistent paired-peer registry.
///
/// One row per paired peer:
///   peer_id         TEXT PRIMARY KEY — deterministic UUID from first 16 bytes
///                   of the peer's Ed25519 public key (upsert deduplication).
///   public_key      BLOB — raw 32-byte Ed25519 public key (verifying key).
///   family_seed     INT  — HyperplaneFamilySpec.seed (LE u64 stored as INT64).
///   family_dimension INT  — HyperplaneFamilySpec.dimension (u32 stored as INT64).
///   paired_at       TEXT — ISO8601 wall-clock timestamp (DATE = TEXT per schema
///                   invariants — never REAL).
///
/// enable() drains this table into `state.paired_peers` so pairing survives
/// estate reopen without re-calling pair().
pub(super) const FED_PEERS_TABLE: &str = "_fed_peers";
