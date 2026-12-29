//! ResidentArrayStore — packed `.vec` sidecar format, write, append,
//! tombstone, and compaction.
//!
//! Manages the on-disk `.vec`
//! sidecar that lets the engine load the entire resident array in one
//! read rather than N per-row SQLite fetches (arch spec §3.2).
//!
//! On-disk format (all integers little-endian, arch spec §4.2):
//!
//!   magic(4)           = 0x56 0x45 0x43 0x31  ("VEC1")
//!   version(2)         = 0x04 0x00 (LE u16 0x0004)
//!   kind(1)            = VectorKind raw value (0 = binary)
//!   stride(4)          = bytes per vector slot (LE u32)
//!   count(4)           = total allocated slots (LE u32)
//!   live_count(4)      = live (non-tombstoned) slots (LE u32)
//!   generation_count(4) = entries of the serving-generation stamp (LE u32)
//!   generations        = (4B len | model_id UTF-8 | 8B LE i64 serving_generation)*
//!                        in ascending model_id order
//!   tombstone_words(4) = number of u64 tombstone words (LE u32)
//!   tombstones(8×T)    = tombstone bitset (u64 LE each)
//!   vectors(count×stride) = packed vector bytes
//!   keys(variable)     = count key records (see encode_key)
//!   partition_index    = 4B count | (key_len|key_bytes|4B lo|4B hi)*
//!                        the model runs, in slot order, tiling [0, count)
//!                        (see `ModelPartitionEntry`)
//!
//! The format is byte-identical across implementations (arch spec §4.3).
//!
//! The sidecar is loaded via `fs::read()` on all platforms (heap read).
//!
//! The SQLite `vectors` table is always the source of truth. The sidecar
//! is a regenerable cache. `rebuild_from` regenerates it from a (key, bytes)
//! list, laying the slots out grouped by model.
//!
//! LAYOUT: every write path keeps each model's slots together, so a scan
//! scoped to one model walks that model's runs and no other slots. A rebuild
//! or compaction groups the slots by model (one run per model); an appended
//! batch is grouped by model before it lands (at most one run per model);
//! tombstoning leaves the layout alone. Interleaved single appends scatter a
//! model over many runs, and `needs_compaction` answers that, like a high
//! tombstone ratio, by compacting.
//!
//! WRITE-AMORTISATION POLICY (import/migration-scale ingestion):
//! The per-row sidecar rewrite was O(N) bytes per write, so a bulk import of
//! N vectors cost O(N²) bytes written. Two amortised paths replace it:
//!
//!   • `append_batch(records)` — extends the in-memory array with all N
//!     records in one pass and writes the sidecar EXACTLY ONCE. Bulk import
//!     drives this, so a batch of N costs one sidecar write, not N.
//!
//!   • `append_deferred(key, bytes)` — the single-add write-behind path. It
//!     mutates the in-memory array and sets `is_dirty` WITHOUT writing the
//!     sidecar. The caller (`VectorStore`) flushes via `flush()` at a quiesce
//!     point (close, explicit flush, batch boundary). A process killed before
//!     the flush loses only the sidecar cache: the `vectors` table still holds
//!     every row, and the next open detects the live-count mismatch and
//!     rebuilds the sidecar from the table. Crash safety is therefore
//!     unchanged — the table remains the single durable source.
//!
//! `append(key, bytes)` is the immediate-write path for eager callers.
//!
//! `unsafe` here is confined to `process_is_alive`, which probes whether
//! another process still runs before cleanup removes its per-write temp.

use crate::engine::key::VectorRecordKey;
use crate::engine::payload::VectorKind;
use crate::engine::resident::{model_major_order, ModelPartitionEntry, ResidentVectorArray};
use crate::engine::resident_cell::ResidentCell;
use crate::error::SynapseKitError;
use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::OnceLock;

mod accessors;
mod append;
mod append_batch;
mod compaction_helpers;
mod default_compaction_threshold;
mod flush;
mod generation_stamp;
mod key_codec;
mod le_reads;
mod load_and_rebuild;
mod parse_sidecar;
mod partition_codec;
mod process_is_alive;
mod stale_temps;
mod tombstone;
mod vec_magic;
mod vec_version;
mod write_sidecar;
#[cfg(test)]
mod tests;

pub use default_compaction_threshold::DEFAULT_COMPACTION_THRESHOLD;
pub use generation_stamp::GenerationStamp;
pub use vec_magic::VEC_MAGIC;
pub use vec_version::VEC_VERSION;
use key_codec::{decode_key, encode_key};
use le_reads::{check_bounds, read_le_i64, read_le_u16, read_le_u32, read_le_u64, read_utf8_string};
use partition_codec::{decode_partitions, encode_partitions};
use process_is_alive::process_is_alive;

// ── ResidentArrayStore ────────────────────────────────────────────────────

/// Manages the `.vec` sidecar and the in-memory `ResidentVectorArray`.
///
/// Not `Send` by default because it holds mutable state. Callers that
/// need concurrent access must wrap in `Arc<Mutex<_>>`.
pub struct ResidentArrayStore {
    sidecar_path: PathBuf,
    compaction_threshold: f64,
    /// The cell that owns the current in-memory array. The store is its only
    /// writer; a `BruteForceIndex` that follows the cell reads it without
    /// holding a copy, so appends grow the buffers in place (see
    /// `ResidentCell`).
    cell: ResidentCell,
    /// Live slots by full key, built on first use after any wholesale
    /// replacement of `array` (load, eager write, compaction) and maintained
    /// by the in-place paths, so a tombstone by key costs the key's slots,
    /// not a scan of every slot.
    key_index: Option<std::collections::HashMap<VectorRecordKey, Vec<usize>>>,
    /// The serving-generation registry the array was built under, written
    /// into the sidecar header on every persist and read back on load. Set by
    /// `rebuild_from`; `append`, `tombstone` and `compact` carry it forward.
    generation_stamp: GenerationStamp,
    /// Count of on-disk sidecar writes in this store's lifetime.
    ///
    /// Incremented once per `write_sidecar` call (rebuild, append,
    /// append_batch, tombstone, compact). Exposed for test assertions only:
    /// the import-scale regression test asserts a bulk ingest of N vectors
    /// costs O(batches) sidecar writes, not O(N).
    sidecar_write_count: usize,
    /// True when the in-memory array has diverged from the on-disk sidecar.
    ///
    /// Set by `append_deferred` / `tombstone_deferred` (write-behind), cleared
    /// by any sidecar write. Crash safety is unaffected: the `vectors` table is
    /// the durable source and `VectorStore::ensure_index_built_locked` rebuilds
    /// the sidecar from the table when its generation stamp or its live count
    /// (counted from the tombstone bitmap) disagrees with the table.
    is_dirty: bool,
}
