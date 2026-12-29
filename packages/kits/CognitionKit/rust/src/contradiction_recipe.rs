//! Contradiction / odd-one-out: the "what doesn't fit" recipe (Lens 5, Surprise).
//! Recall a set, score each drawer's content cohesion with its peers (mean
//! shingle similarity), and flag drawers whose cohesion is anomalously LOW
//! (a negative-z outlier).
//!
//! Read-only. Cohesion uses NeuronKit `shingle_similarity`; outliers come from
//! NeuronKit `anomalies`.

mod contradiction_output;
mod run_contradiction;

pub use contradiction_output::ContradictionOutput;
pub use run_contradiction::run_contradiction;

#[cfg(test)]
mod support;
#[cfg(test)]
mod tests;
