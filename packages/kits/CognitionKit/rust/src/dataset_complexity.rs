//! Dataset column entropy. Runs `neuron_kit::complexity` (f32 counts, Shannon
//! entropy, optional mutual information) over caller-supplied column value
//! slices. The tool layer fetches the slices from DatasetStore.
//!
//! ## Null handling
//! `None` values in `column_a` / `column_b` are EXCLUDED from the entropy
//! computation and counted separately in `null_count`. For the two-column
//! (mutual information) case, rows where EITHER column is `None` are excluded
//! from both distributions (only jointly non-null pairs contribute).
//!
//! ## Tie-breaking / determinism
//! Distinct values are sorted alphabetically before the count array is built,
//! the same ordering as `complexity_recipe::distribution`. Entropy depends only
//! on the distribution, so bin order does not change it. A fixed order does make
//! the joint matrix deterministic, which mutual information requires.

mod column_entropy_output;
mod run_dataset_column_entropy;

pub use column_entropy_output::ColumnEntropyOutput;
pub use run_dataset_column_entropy::run_dataset_column_entropy;

#[cfg(test)]
mod tests;
