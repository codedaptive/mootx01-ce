//! ResidentVectorArray — packed fixed-stride in-memory array.
//!
//! Holds all vectors for a
//! single lane (kind + stride) in one contiguous byte slice, with a
//! separate keys vec and a run table that says which slots belong to which
//! model. Each model's slots sit together (see `ModelPartitionEntry`), so a
//! scan scoped to one model walks that model's slots and no others.
//!
//! Tombstones use a compact bitset: bit `i` in `tombstones[i/64]` at
//! position `i % 64` marks slot `i` as logically deleted. The brute-force
//! scanner skips tombstoned slots. Compaction of this low-level struct is
//! triggered by the concrete index calling `build()`. The higher-level
//! `ResidentArrayStore` that wraps this struct auto-compacts (in-memory
//! array + sidecar) once the tombstone ratio crosses the 0.25 threshold on
//! an eager write; deferred appends skip that check until `flush`, which
//! evaluates it.

use crate::engine::key::VectorRecordKey;
use crate::engine::payload::VectorKind;
mod model_major_order;
mod model_partition_entry;
mod model_run_floor;
mod model_run_slots_per_run;
mod model_runs;
mod resident_vector_array;
mod slots;
#[cfg(test)]
mod tests;

pub use model_major_order::model_major_order;
pub use model_partition_entry::ModelPartitionEntry;
pub use model_run_floor::MODEL_RUN_FLOOR;
pub use model_run_slots_per_run::MODEL_RUN_SLOTS_PER_RUN;
#[cfg(test)]
pub(crate) use resident_vector_array::array_clone_count;
pub use resident_vector_array::ResidentVectorArray;
