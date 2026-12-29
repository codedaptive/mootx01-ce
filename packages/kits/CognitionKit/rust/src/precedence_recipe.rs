//! Precedence — temporal causality antecedent recipe (Lens 3, Prediction).
//!
//! Accepts pre-fetched `TemporalAuditEntry` slices. Callers read them with
//! `genius_locus_kit::event_lag_pairs` and pass the result here.
//!
//! Folds the entry slice into T-matrix deltas using
//! `TemporalCausalityFold::fold`, then ranks the antecedent field-value
//! coordinates most predictive of `target`, delegating to
//! `neuron_kit::precedence`. Read-only.

mod precedence_output;
mod run_precedence;

pub use neuron_kit::{precedence, AntecedentRank};
pub use precedence_output::PrecedenceOutput;
pub use run_precedence::run_precedence;

#[cfg(test)]
mod support;
#[cfg(test)]
mod tests;
