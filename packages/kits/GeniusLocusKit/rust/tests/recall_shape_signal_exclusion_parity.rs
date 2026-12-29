// recall_shape_signal_exclusion_parity.rs
//
// Behavioural parity tests for the `signal:*` column-budget keys (COL-1) in
// the UnionBest + MatrixAware weighted score. Mirrors Swift
// RecallShapeSignalExclusionTests.swift:
//
//   (a) `signal:graph` = 0 with a constant GraphCache changes fused finals
//       relative to neutral AND, for every shared drawer, reads at or above the
//       per-lane `graph` = 0 final (exclusion redistributes the graph budget;
//       per-lane zeroing only drops it); strictly above for at least one.
//   (b) `signal:agreement` = 0 reads strictly below neutral for every hit.
//   (c) None shape == a shape with every `signal:*` key at 1.0, byte-identical.
//   (d) the six ablation presets each set exactly one `signal:*` key at 0.
//
// The integration program loads this file by path, so each piece names its
// file explicitly (a plain `mod` would resolve beside this file there).

#[path = "recall_shape_signal_exclusion_parity/support.rs"]
mod support;
#[path = "recall_shape_signal_exclusion_parity/signal_keys.rs"]
mod signal_keys;
#[path = "recall_shape_signal_exclusion_parity/automatic_exclusion.rs"]
mod automatic_exclusion;
#[path = "recall_shape_signal_exclusion_parity/candidate_lane_presets.rs"]
mod candidate_lane_presets;

pub(crate) use support::two_drawer_estate;
