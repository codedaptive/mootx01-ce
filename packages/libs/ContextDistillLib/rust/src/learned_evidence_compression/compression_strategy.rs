//! `CompressionStrategy`: deterministic, learned-preferred or learned-required.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompressionStrategy { Deterministic, LearnedPreferred, LearnedRequired }
