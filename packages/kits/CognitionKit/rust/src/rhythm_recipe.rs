//! Rhythm: fingerprint bit-activity periodicity recipe (Lens 2, Prediction+Time).
//!
//! Two entry points:
//!
//! - `run_rhythm(buckets, bucket_duration_seconds, top_k)`: pure function
//!   accepting pre-fetched buckets. Use when the caller already holds the bit
//!   series (e.g. from a prior `DrawerStore::fingerprint_bit_series` call).
//!
//! - `run_rhythm_from_estate(coord, handle, bit, bucket_seconds, bucket_count,
//!   ending_at, top_k)`: estate-driven entry point. Calls
//!   `EstateCoordinator::fingerprint_bit_series` to read the bit series through
//!   the GLK layer boundary (B-1), then runs the FFT lens.
//!
//! Read the bit series through `run_rhythm_from_estate`, not the store, so the
//! GLK boundary holds.
//!
//! Pure FFT lens: `neuron_kit::rhythm`. Read-only.

mod rhythm_output;
mod run_rhythm;
mod run_rhythm_from_estate;

pub use neuron_kit::{rhythm, DominantPeriod};
pub use rhythm_output::RhythmOutput;
pub use run_rhythm::run_rhythm;
pub use run_rhythm_from_estate::run_rhythm_from_estate;

#[cfg(test)]
mod tests;
