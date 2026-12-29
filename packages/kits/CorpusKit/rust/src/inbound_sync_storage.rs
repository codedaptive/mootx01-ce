//! `CorpusInboundSyncStorage`: the standalone corpus's inbound sync seam (S-211, S-217,
//! S-218).
//!
//! A `Storage` wrapper a sync engine is handed for a standalone corpus estate. It applies the
//! erasure rules on the sync-tagged writes the engines use (`insert_sync`, `upsert_sync`,
//! `delete_sync`, on the storage and inside its transactions) and forwards everything else to
//! the wrapped storage unchanged:
//!
//! - **`chunks` insert or upsert.** (1) Id form: a row whose `id` is not a key (see Keys) is
//!   refused with `ConstraintViolation` before anything is read or written; forwarded, such
//!   an id would be stored in `chunks.id` and fail every later read of it. (2) Write-once:
//!   when a row with the value's key is already held, the write is a no-op and no column
//!   changes; this also absorbs the `{id}`-only update a peer's local scrub ships. (3)
//!   Otherwise a row whose `source_id` is missing or not text is refused with
//!   `ConstraintViolation` and nothing is written. (4) Otherwise, when `corpus_erasures` holds
//!   a row for the value's `source_id` and the chunk's stamp (`physical_time`,
//!   `logical_count`, `node_id`) is at or before the erasure stamp, the row is written with
//!   `text` "" and `content_hash` NULL and every other column as received but `id` (see Keys);
//!   a chunk whose stamp columns cannot be read counts as covered, and a held erasure whose
//!   stamp cannot be read fails the write. (5) Otherwise the row is written as received but
//!   `id`. `corpus_metadata` is not touched by a chunk write. The read and the write share one
//!   transaction when the write is not already inside one.
//! - **Keys.** An `id` is a key when it is a typed UUID or the canonical 36-character
//!   hyphenated text, in any case (upper, lower or mixed). The simple, braced and urn
//!   spellings, and a missing or other-typed `id`, are not keys: a chunk or an erasure under
//!   one is refused. An accepted chunk or erasure is written under the typed UUID
//!   (`TypedValue::Uuid`), never the received spelling, so storage holds one encoding of every
//!   key (on SQLite, the upper-case text), and the held-key lookup, write-once and the bounded
//!   scrub all match it by the typed value.
//! - **`corpus_erasures` insert or upsert.** The immutable fact is keyed by its own source
//!   and stamp (`erasure_uuid`); a duplicate writes no fact. The maximum across the source's
//!   facts is folded on read. Chunks covered by that frontier are scrubbed, their queued
//!   payloads retired through initialized engines' public APIs, and the source's root recomputed
//!   (`BundleStore::scrub_covered` rules; the `corpus_metadata` row is always written, with a
//!   NULL root when no unscrubbed chunk remains), in one transaction when the write is not
//!   already inside one. The stored stamp then raises the wrapped storage's shared estate
//!   chunk clock (`EstateClocks::raise_chunks`), so a later local chunk is stamped after the
//!   erasure. A row whose `id` is not its `source_id`'s derived key, whose `source_id` is not
//!   text, or whose stamp columns are missing, not integers, or (`logical_count`, `node_id`)
//!   outside i32 is refused with `ConstraintViolation` and nothing is written.
//! - **`corpus_erasures` delete.** A no-op that deletes nothing and returns 0: an erasure is
//!   never retracted.
//! - **Conflict target.** A `chunks` or `corpus_erasures` upsert conflicts on `id` whatever
//!   conflict columns the caller names, so no caller-chosen column (`source_id`, or an empty
//!   list) can select another held row and replace it.
//! - **Table names.** On every sync-tagged write the table name is matched against `chunks`
//!   and `corpus_erasures` without regard to ASCII case, and a write that names either reaches
//!   the backend under the lower-case name, a `chunks` delete included. SQLite resolves table
//!   names the same way, so `"CHUNKS"` or `"Corpus_Erasures"` names the guarded table there;
//!   matched exactly, such a spelling would reach the backend as an unguarded write. Only ASCII
//!   letters fold, as in SQLite. Any other table is forwarded under the name the caller sent.
//!
//! The rules hold the same whether an engine calls `insert_sync` or `upsert_sync`. Plain
//! (`insert`, `upsert`, `update`, `delete`) writes are local and pass through unchanged.
//!
//! `CorpusKitSync::enable` supplies this wrapper to the public engine, recording durable
//! initialization intent before enable and completion afterwards. An unresolved intent
//! rejects apply with a retryable BackendUnavailable, so pending-skew replay retains the record.
//! No shipping standalone application composer is scheduled. Swift twin: `CorpusInboundSyncStorage`.

mod chunk_write;
mod corpus_error;
mod corpus_inbound_sync_storage;
mod erasure;
mod guarded_table;
mod inbound_rows;
mod inbound_rows_row_store;
mod inbound_transaction;
mod row_key;
mod sync_write;
mod transaction_handles;

use chunk_write::chunk_write;
use corpus_error::corpus_error;
pub use corpus_inbound_sync_storage::CorpusInboundSyncStorage;
use erasure::Erasure;
use guarded_table::GuardedTable;
use inbound_rows::InboundRows;
use inbound_transaction::InboundTransaction;
use row_key::row_key;
use sync_write::SyncWrite;
use transaction_handles::TransactionHandles;

/// The chunks table's name.
const CHUNKS_TABLE: &str = "chunks";

/// The key column of `chunks`, the conflict target of every seam chunk upsert
/// (`erasure_store::merge_into` writes `corpus_erasures` on the same column).
const ID_COLUMN: &str = "id";
