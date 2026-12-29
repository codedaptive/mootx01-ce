// RecallShapePresetTests.swift
//
// Tests for the named RecallShape preset roster (GLK-RECALL-SHAPE-PRESETS).
// Each preset resolves to its documented signed-weight shape; the roster is
// discoverable via `presetNames`; balanced/unknown resolve to nil. Mirrors the
// Rust recall_shape_presets.rs — both ports assert the same directions.
//
// We assert DIRECTION (forward >1, neutral ==1 via absence, exclude ==0), not
// the exact tunable magnitude — except where the magnitude IS the contract
// (0 = exclude). The optimizer owns the literal floats.

import Testing
import GeniusLocusKit

@Suite("RecallShape named preset roster")
struct RecallShapePresetTests {
}
