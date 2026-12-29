//! `CompressionStatus`: the outcome of one compression.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompressionStatus { Compressed, Unchanged, CompressionSkipped, BudgetUnmet, Unavailable }
