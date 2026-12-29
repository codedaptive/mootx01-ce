// recall_plan_equivalence.rs — RECALL-PLAN-01 § 5 / § 9: the union-best
// recall (plan, fetch, compute, select) and its shared pool, both ports.
// Twin of Swift RecallPlanEquivalenceTests.swift:
//   1. three fixtures (the four-drawer estate with a span source and a
//      tunnel, the MMR-2 cross-port fixture, the cross-encoder stage estate
//      with a fake pair scorer) × every formula × MatrixAware and Raw × Full
//      and Structured × log off and on: a call served from the per-handle
//      fetch cache returns what a cold call returns: equal hits (ids in
//      order, explanations, bodies, span evidence, every score column bit
//      for bit), lane ranks, withheld counts, dense status, degraded stages,
//      cross report and union profile, and the served call reads no lane and
//      no pool;
//   2. with the log on, the two calls' log files are equal byte for byte;
//   3. two techniques on one call: under the log, every technique's logged
//      rank equals the rank it logs when its own formula is selected, ratings
//      included;
//   4. read counts: batched engrams and payloads, no per-id read, one pool
//      load; a second call of the same question reads no lane and no pool; a
//      capture in between makes it read again.
//
// The integration program loads this file by path, so each piece names its
// file explicitly (a plain `mod` would resolve beside this file there).

#[path = "recall_plan_equivalence/support.rs"]
mod support;
#[path = "recall_plan_equivalence/served_equals_cold.rs"]
mod served_equals_cold;
#[cfg(feature = "developer")]
#[path = "recall_plan_equivalence/technique_ranks.rs"]
mod technique_ranks;
#[path = "recall_plan_equivalence/read_counts.rs"]
mod read_counts;

pub(crate) use support::{cross_stage, four_drawer, mmr};
// Only the integration program (integration/recall_golden_capture/support.rs)
// names this type; no unit piece does, so the unit program would call it unused.
#[allow(unused_imports)]
pub(crate) use support::Fixture;
