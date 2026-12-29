//! Per-node bundle-algebra count-vector store.
//!
//! Persistence for the bundle-algebra count-vector aggregates: one row
//! per (wing, room, bundleKind) in the `node_bundles` table. The
//! per-row drawer fingerprint is never stored; only these aggregates
//! are. The store reads and writes the count-vector; the `BundleMaterializer`
//! computes it from the active drawer set.
//!
//! Bundle layout per spec § 11.6:
//!
//! - `BundleKind::ActiveA` (column value `"A"`) — the active centroid,
//!   the fold of the node's currently active members. Cannot be
//!   maintained incrementally because the count-vector fold does not
//!   subtract; recomputed wholesale.
//! - `BundleKind::DepartedB` (column value `"B"`) — the departed
//!   accumulator, eager-folded at departure time.
//!
//! ## Wire encoding
//!
//! `counts` is stored as a 1024-byte BLOB of 256 `u32` values. The words are
//! little-endian, so the bytes match the Swift wire format. `n` is stored in
//! its own column so the BLOB layout is positional and self-describing.
//!
//! ## Design notes
//!
//! Time enters as `now: i64` epoch milliseconds, so the store stays deterministic.
//! The store is a synchronous struct, because the persistence-kit trait surface
//! is sync and backend serialization is the concrete store's job. A row whose
//! BLOB is not 1024 bytes is refused with `LocusKitError::InvalidContent`
//! rather than panicking the substrate.

// Substrate math is not reimplemented here. SimHash, Hamming distance,
// OR-reduce, Fingerprint256 ops, HammingNN top-K, HLC tick, MatrixDecay, the
// audit-log fold, Bradley-Terry, NMF, FFT, eigenvalue centrality and every
// other substrate primitive live in substrate-types, substrate-kernel or
// substrate-ml, and are conformance-gated. The write gate, `audit_gate::admit`,
// lives in substrate-lib (`substrate_lib::audit_gate`). See
// docs/engineering/HARNESS_REFERENCE.md and
// packages/libs/Substrate{Types,Kernel,ML,Lib}/AGENTS.md.

mod bundle_kind;
mod bundle_kind_column_value;
mod node_bundle_store_new;
mod node_bundle_store_read;
mod node_bundle_store_struct;
mod node_bundle_store_wire;
mod node_bundle_store_write;
mod room_bundle;
mod table;
#[cfg(test)]
mod tests;

pub use self::bundle_kind::BundleKind;
pub use self::node_bundle_store_struct::NodeBundleStore;
pub use self::room_bundle::RoomBundle;
