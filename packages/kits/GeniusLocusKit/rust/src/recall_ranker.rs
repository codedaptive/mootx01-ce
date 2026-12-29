//! The Ranker: the one scoring site of every scored recall.
//!
//! A recall path's lanes PROPOSE candidates and fill the rows (`RecallRows`:
//! one slot per candidate, every signal column scored for every slot, plus
//! each lane's rank); the Ranker takes those rows and a Shape, switches on
//! the Shape's FORMULA, computes one score per row, hands the scores to the
//! caller's selector (the union-best MMR, or a plain sort), writes the recall
//! signal log when one is configured, and returns each row's id with its
//! final rank. No recall path computes a final score of its own.
//!
//! A FORMULA is a function over the atomic columns, not a weight vector: two
//! formulas may transform the same column differently (a log, a square, a
//! rank position, a threshold) and combine the columns differently, because
//! the relation a recall looks for and the length of the answer it expects
//! change which arithmetic is right. Tunable constants inside a formula live
//! in its parameter table (`RankContext::parameters`), so an estate or a wing
//! tunes a formula without a code change while the math stays in code where
//! the twin tests `recall_ranker_tests.rs` and `RecallRankerTests.swift` pin it.

mod agreement_bonus;
mod evidence_bucket;
mod evidence_buckets;
mod evidence_unranked_bucket;
mod every_formula_scores;
mod lane_rank_keys;
mod normalised;
mod parameters;
mod rank;
mod rank_context;
mod rank_utility_lane_weights;
mod rank_utility_term;
mod rank_utility_terms;
mod ranked_row;
mod rating_weight;
mod recall_formula;
mod recall_rows;
mod score;
#[cfg(feature = "developer")]
mod magnitude_keys;
#[cfg(feature = "developer")]
mod write_log;

pub use agreement_bonus::AGREEMENT_BONUS;
pub use evidence_bucket::evidence_bucket;
pub use evidence_buckets::EVIDENCE_BUCKETS;
pub use evidence_unranked_bucket::EVIDENCE_UNRANKED_BUCKET;
pub use every_formula_scores::every_formula_scores;
pub use lane_rank_keys::LANE_RANK_KEYS;
pub use normalised::normalised;
pub use parameters::parameters;
pub use rank::rank;
pub use rank_context::RankContext;
pub use rank_utility_lane_weights::RANK_UTILITY_LANE_WEIGHTS;
pub use rank_utility_term::RankUtilityTerm;
pub use rank_utility_terms::rank_utility_terms;
pub use ranked_row::RankedRow;
pub use rating_weight::RATING_WEIGHT;
pub use recall_formula::RecallFormula;
pub use recall_rows::RecallRows;
pub use score::score;
#[cfg(feature = "developer")]
pub use magnitude_keys::MAGNITUDE_KEYS;
