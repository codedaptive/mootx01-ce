// recall_shape_presets.rs
//
// Unit tests for the named RecallShape preset roster (GLK-RECALL-SHAPE-PRESETS).
// Each preset resolves to its documented signed-weight shape; the roster is
// discoverable via PRESET_NAMES; balanced/unknown resolve to None. Mirrors the
// Swift RecallShapePresetTests.swift — both ports assert the same directions.

// A preset resolves to the EXACT lane keys it documents, at the directions
// (forward >1, neutral ==1 via absence, exclude ==0, suppress <0) the roster
// specifies. We assert direction, not the exact tunable magnitude, except where
// the magnitude IS the contract (0 = exclude).

mod anti_similarity;
mod float_metric;
mod frontier_k;
mod lane_presets;
mod matrix_presets;
mod roster;
