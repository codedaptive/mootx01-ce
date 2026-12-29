//! The per-column weight budget the UnionBest + MatrixAware weighted score
//! applies AFTER `signal:*` exclusion and redistribution.
//!
//! `RecallWeights::adaptive` hands the scoring loop a budget per column. An
//! EXCLUDED column drops out of the budget and the budget it held is
//! redistributed proportionally over the columns that remain, so the included
//! columns always sum to the same total the optimizer assigned. A column left
//! in the budget with no signal would lose its mass, and the agreement bonus is
//! a FIXED magnitude (0.05) outside the normalised budget, so it would weigh
//! relatively heavier.
//!
//! ## Semantics of a `signal:*` weight `s` (see `RecallShape::SIGNAL_*`)
//!
//! - key absent, or `s == 1.0` — NEUTRAL. With every key neutral and no absent
//!   column the resolved budget is BYTE-IDENTICAL to `RecallWeights`
//!   (`total / total` is exactly 1.0; `1.0 × w × 1.0` is exactly `w`).
//! - `s == 0` — EXCLUDE. The column's budget leaves the included total and the
//!   remaining included columns are scaled by `total / included_total`.
//! - `s < 0` — SUPPRESS. The column is subtracted; it stays IN the included
//!   total, so suppression never triggers redistribution.
//! - other `s > 0` — SCALE. No redistribution either; only exclusion does.
//!
//! `signal:agreement` is the one key without a budget slice: the agreement
//! bonus is a fixed additive outside `RecallWeights`, so excluding it removes
//! the bonus and redistributes nothing (there is nothing to redistribute).
//!
//! The per-lane keys outside the `signal:` namespace (`locus`, `bm25`, `hamming`,
//! `dense`, `fieldFit`, `coOccurrence`, `temporal`, `graph`, `preference`) keep
//! their contract: they scale a term WITHOUT redistribution and compose
//! multiplicatively on top of this budget.

#[allow(clippy::module_inception)]
mod recall_signal_budget;
mod signal_column;

pub use recall_signal_budget::RecallSignalBudget;
pub use signal_column::SignalColumn;
