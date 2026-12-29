//! The Ranker's formula library over hand-built rows. Twin of Swift
//! `RecallRankerTests.swift`: the same four rows, the same expected orders
//! and scores for every formula, the parameter precedence, and the selector
//! contract (scores in, final ranks out) with the log line.

mod parameters;
mod rank_utility;
mod rrf;
mod score_formulas;
mod selector;
mod support;
