//! SyncRecord wire format.
//!
//! SyncRecord wraps a PersistenceKit TableChange with sync metadata
//! (schema version, kit id, HLC). The receiver decodes, validates
//! schema and kit, and applies the change through its local
//! PersistenceKit. Schema or kit mismatch is counted as a conflict
//! and the record is skipped; no retry queue is present.

// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// The substrate publishes conformance-gated implementations of every
// primitive listed in docs/engineering/HARNESS_REFERENCE.md. If you
// need a SimHash, Hamming distance, OR-reduce, Fingerprint256 op,
// HammingNN top-K, HLC tick, AuditGate admit, MatrixDecay, audit-
// log fold, Bradley-Terry update, NMF, FFT, eigenvalue centrality,
// or any other substrate primitive, it's already in substrate-types,
// substrate-kernel, or substrate-ml. CI catches drift four ways.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────

mod column_hlc_map;
mod deserialize_timestamp_seconds;
mod fingerprint_wire;
mod max_timestamp_seconds;
mod packed_hlc;
mod sync_event_kind;
mod sync_record;
mod sync_value_array_seed;
mod sync_value_box;
mod sync_value_box_deserialize;
mod sync_value_box_from_typed_value;
mod sync_value_box_max_array_depth;
mod sync_value_box_raw;
mod sync_value_box_seed;
mod sync_value_box_serialize;
mod sync_value_map;
mod typed_value_try_from_sync_value_box;

pub use column_hlc_map::ColumnHLCMap;
pub use fingerprint_wire::FingerprintWire;
pub use packed_hlc::PackedHLC;
pub use sync_event_kind::SyncEventKind;
pub use sync_record::SyncRecord;
pub use sync_value_box::SyncValueBox;
pub use sync_value_map::SyncValueMap;
