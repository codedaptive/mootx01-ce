//! The compute unit each encoder lane asks for: an operator opt-out from the
//! Neural Engine (Bob's rule: every encoder runs on the engine), read from
//! the estate settings `config.json`:
//!
//! ```json
//! "encoder": { "compute_unit": "neural-engine", "bulk_compute_unit": "gpu" }
//! ```
//!
//! - `compute_unit` governs the recall lane: query encoding in every recall
//!   and the applied rerank's pair scoring.
//! - `bulk_compute_unit` governs the bulk lanes: the span-encode duty (span
//!   and fact vectors), the fact-vector pass the import tails run, the
//!   `--backfill-only` span encoder, and whole-pool cross scoring under the
//!   developer signal log.
//!
//! Both default to `neural-engine`; values are `neural-engine`, `gpu` or
//! `cpu` (CorpusKit `PlacementUnit`, the wire's spelling). While the two
//! match, the bulk lanes use the recall lane's encoder and no second program
//! is loaded. When an operator sets a different `bulk_compute_unit`, the
//! bulk lane builds its own encoder on first use and holds it until close
//! (`coordinator/span_encoder_for_lane.rs`). A unit the runtime cannot
//! honour falls back in the order neural-engine, gpu, cpu, and the placement report says so.
//!
//! The read follows the fact-extraction settings: the file must be
//! well formed (`json_is_well_formed`), parse, repeat no key
//! (`json_has_duplicate_keys`) and be an object; `encoder` must be an
//! object; each key is a string naming a unit. Anything else is refused with
//! the key named, and the caller keeps the engine for both lanes and reports
//! the refusal. A missing file, section or key is the default.

mod bulk_compute_unit_key;
mod compute_unit_key;
#[allow(clippy::module_inception)]
mod encoder_compute_units;
mod encoder_lane;
mod section;
mod unit_named;
#[cfg(test)]
mod encoder_compute_units_tests;

pub use bulk_compute_unit_key::BULK_COMPUTE_UNIT_KEY;
pub use compute_unit_key::COMPUTE_UNIT_KEY;
pub use encoder_compute_units::EncoderComputeUnits;
pub use encoder_lane::EncoderLane;
pub use section::SECTION;
pub use unit_named::unit_named;
