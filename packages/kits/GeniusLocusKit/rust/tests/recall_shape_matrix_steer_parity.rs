// recall_shape_matrix_steer_parity.rs
//
// Parity tests for 6b-modifiers-matrix-steer: the five matrix/graph/preference
// columns (fieldFit, coOccurrence, temporal, graph, preference) are now
// RecallShape-steerable in the unionBest MatrixAware weighted-column score, with
// the same signed semantics as the retrieval lanes (1.0 neutral, 0 excludes,
// <0 suppresses). Mirrors Swift RecallShapeMatrixSteerTests.swift.
//
//   (a) fieldFit weight 0 zeroes the fieldFit column's effect on the fused score.
//   (b) fieldFit weight < 0 SUBTRACTS the column — strictly lower than weight 0.
//   (c) a temporal-up shape ranks the temporally-relevant drawer no lower than a
//       temporal-down shape — temporal steering is live.
//   (d) with a constant GraphCache (0.8) / PreferenceStore (0.9) registered, the
//       graph / preference columns are LIVE: excluding them (weight 0) changes a
//       fused final, and graph weight < 0 subtracts strictly below weight 0 —
//       mirroring Swift RecallShapeMatrixSteerTests (a)/(b)/(c). This closes the
//       cross-port RecallShape steering parity violation (Rust no longer hardcodes the columns dark).
//   (e) nil shape == an explicit all-ones shape over EVERY steerable key is
//       BYTE-IDENTICAL (back-compat).
//
// A MatrixTier rebuilt from the captured drawers' own audit log plus a seeded
// temporal prior makes fieldFit / coOccurrence / temporal non-zero, exactly as the
// Swift test builds the tier via MatrixTier.rebuild(from: auditLog).
//
// This file is also loaded by `#[path]` from the integration program, so each
// piece is declared with an explicit path that resolves from either program.

#[path = "recall_shape_matrix_steer_parity/back_compat.rs"]
mod back_compat;
#[path = "recall_shape_matrix_steer_parity/field_fit.rs"]
mod field_fit;
#[path = "recall_shape_matrix_steer_parity/live_columns.rs"]
mod live_columns;
#[path = "recall_shape_matrix_steer_parity/support.rs"]
mod support;
#[path = "recall_shape_matrix_steer_parity/temporal.rs"]
mod temporal;

pub(crate) use support::two_drawer_estate;
