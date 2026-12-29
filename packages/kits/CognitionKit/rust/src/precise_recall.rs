//! PreciseRecall: the precise-recall recipe, and the executor for the ablation
//! harness.
//!
//! A coarse grab can find the right drawer at found@10 and still miss it at
//! found@1. The recipe works the precise end in three steps: a GLK fetch, a NAMED
//! reduction composition, then a bounded reduce that surfaces the exact answer
//! above its near-duplicate distractors.
//!
//! The ascent (pure sequencing; the recipe owns no math and no substrate state):
//!   a. GLK FETCH (coarse grab): a `GLKRecallRequest` in `.unionBest` mode with
//!      `.raw` scoring over a GENEROUS candidate pool (`pool`, default 30).
//!      `.unionBest` fuses LocusKit + CorpusKit (BM25 + vector + dense); `.raw`
//!      is the high-recall lane. Nothing is pruned here. Every hit carries its
//!      DENSE signal (the `RecallScoreVector`) and the structured drawer's
//!      lattice anchor.
//!   b. REDUCTION COMPOSITION (the precision step): each pooled hit becomes a
//!      `ReductionCandidate` carrying that dense signal + content, and the NAMED
//!      composition (`composition`, default `text`) scores and re-ranks the pool.
//!   c. BOUNDED REDUCE: the composition returns the top `limit`. The reduce only
//!      RE-ORDERS the coarse pool and truncates; it never prunes below `limit`.
//!
//! Narrow-then-hydrate (B-10a): the pool is fetched once at `.full`, so every hit
//! carries its body in one scored recall. The body map backs the hydration closure
//! that `reduce_late` calls for the survivors only, so the survivors need no second
//! substrate round-trip. The recipe never reaches the store itself.
//!
//! TRACE BUDGET (B-10a / F3): `pool_size = pool.max(limit)` is the coarse scan
//! width used for both the recall frame and the request limit; `limit` is the
//! final result count returned to the caller. `trace_limit` is the CALLER'S
//! final limit used by the coordinator for the reward-cycle trace write (not
//! `pool_size`). Internal recalls (origin == Internal, the default) write no
//! trace rows at all.
//!
//! Read-only. Deterministic: the signal components read no clock, the
//! composition fold is a pure function of (query, candidates), and the recipe
//! takes `now` for telemetry; it never calls a clock in the ranking path.

mod default_pool;
mod precise_match;
mod run;

pub use default_pool::DEFAULT_POOL;
pub use precise_match::PreciseMatch;
pub use run::run;

#[cfg(test)]
mod support;
#[cfg(test)]
mod tests;
