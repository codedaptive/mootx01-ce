// reduction_composition/reduction_composition_impl.rs
//
// Inherent impl of `ReductionComposition`.

use crate::reduction_signals::ReductionSignal;

use super::{WeightedSignal, ReductionComposition};

impl ReductionComposition {
    /// Build a composition with the default `mmr_lambda` (0.7, the HybridRecall default).
    pub fn new(name: impl Into<String>, terms: Vec<WeightedSignal>) -> Self {
        ReductionComposition {
            name: name.into(),
            terms,
            mmr_lambda: 0.7,
        }
    }

    /// Build a composition with an explicit `mmr_lambda`.
    pub fn with_lambda(name: impl Into<String>, terms: Vec<WeightedSignal>, mmr_lambda: f64) -> Self {
        ReductionComposition {
            name: name.into(),
            terms,
            mmr_lambda,
        }
    }

    /// The per-candidate terms (everything except the set-level signals).
    pub(super) fn per_candidate_terms(&self) -> Vec<WeightedSignal> {
        self.terms
            .iter()
            .filter(|t| !t.signal.is_set_level())
            .copied()
            .collect()
    }

    /// True when this composition includes an `mmr` diversity re-rank pass.
    pub fn has_mmr(&self) -> bool {
        self.terms.iter().any(|t| t.signal == ReductionSignal::Mmr)
    }

    /// True when this composition includes the `assembly` split-fact expansion.
    pub fn has_assembly(&self) -> bool {
        self.terms.iter().any(|t| t.signal == ReductionSignal::Assembly)
    }

    /// The per-candidate terms that read NO content (the dense signals).
    pub fn dense_per_candidate_terms(&self) -> Vec<WeightedSignal> {
        self.per_candidate_terms()
            .into_iter()
            .filter(|t| !t.signal.needs_content())
            .collect()
    }

    /// True when this composition needs a hydrated body for ANY term.
    pub fn needs_content(&self) -> bool {
        self.terms.iter().any(|t| t.signal.needs_content())
    }
}
