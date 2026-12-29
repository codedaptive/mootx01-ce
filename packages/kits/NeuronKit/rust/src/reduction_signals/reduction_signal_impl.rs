// reduction_signals/reduction_signal_impl.rs
//
// Inherent impl of `ReductionSignal`.

use super::ReductionSignal;

impl ReductionSignal {
    /// The serialization-stable signal name.
    pub fn name(self) -> &'static str {
        match self {
            ReductionSignal::Text => "text",
            ReductionSignal::Hamming => "hamming",
            ReductionSignal::Matrix => "matrix",
            ReductionSignal::Lattice => "lattice",
            ReductionSignal::Bm25 => "bm25",
            ReductionSignal::Vector => "vector",
            ReductionSignal::Dense => "dense",
            ReductionSignal::TokenExact => "tokenExact",
            ReductionSignal::TemporalState => "temporalState",
            ReductionSignal::TemporalText => "temporalText",
            ReductionSignal::Assembly => "assembly",
            ReductionSignal::Mmr => "mmr",
        }
    }

    /// True when this signal is a set-level re-rank/expansion (`mmr`,
    /// `assembly`) rather than a pure per-candidate scorer.
    pub fn is_set_level(self) -> bool {
        matches!(self, ReductionSignal::Mmr | ReductionSignal::Assembly)
    }

    /// True when this signal reads the candidate's TEXT CONTENT (the body):
    /// `text`, `tokenExact`, `mmr`, `temporalText`, `assembly`. The dense lanes
    /// (`hamming`/`matrix`/`lattice`/`bm25`/`vector`/`dense`/`temporalState`)
    /// score body-free.
    pub fn needs_content(self) -> bool {
        match self {
            ReductionSignal::Text
            | ReductionSignal::TokenExact
            | ReductionSignal::Mmr
            | ReductionSignal::TemporalText
            | ReductionSignal::Assembly => true,
            ReductionSignal::Hamming
            | ReductionSignal::Matrix
            | ReductionSignal::Lattice
            | ReductionSignal::Bm25
            | ReductionSignal::Vector
            | ReductionSignal::Dense
            | ReductionSignal::TemporalState => false,
        }
    }
}
