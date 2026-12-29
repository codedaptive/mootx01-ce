//! Recall fingerprint-pruning integration tests.
//!
//! ## What is tested
//!
//! Fingerprint pruning (spec § 7.9.4 step 1): when the filter chain carries a
//! prunable predicate (`HasFeatureFlag` or a composition containing one),
//! `Estate::recall` enumerates the room-level container fingerprints, prunes
//! containers whose OR fingerprint cannot satisfy the chain, and fetches rows
//! only from surviving rooms. These tests verify:
//!
//! 1. **Prune predicates** — `BitmapEvaluator::chain_has_prunable_filter` (§ 1) and
//!    `container_survives` (§ 2) surface directly.
//! 2. **Container-aware recall** (§ 3) — end-to-end: a pruned container contributes
//!    zero rows; surviving containers contribute all matching rows.
//! 3. **Result-identity** (§ 4) — pruning is an optimization, never a result change:
//!    the pruned-path result set matches the non-pruning recall result for the
//!    same frame and fixture (both pass the same `BitmapEvaluator` filter).
//! 4. **Bounded behavior** (§ 5) — `prefix(scan_bound)` is applied after collection
//!    so the pruning path emits at most `scan_bound` rows.
//! 5. **Non-pruning paths** (§ 6) — a chain without a prunable filter returns
//!    every matching row.
//!
//! All tests use the SQLite backend so the full storage round-trip (including
//! the container-fingerprint table) is exercised, matching the conditions of
//! a live estate.
//!
//! The tests live under `recall_pruning_tests/`, one file per section; the SQLite estate
//! fixture is in `support.rs`.

mod support;
mod prune_predicates;
mod container_survives;
mod container_aware_recall;
mod result_identity;
mod bounded_behavior;
mod non_pruning_paths;
