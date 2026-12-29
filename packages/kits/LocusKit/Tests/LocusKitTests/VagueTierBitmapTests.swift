// VagueTierBitmapTests.swift
// The vague-tier bitmap suite; its tests are in VagueTierBitmapTests+*.swift.
import Testing

/// Vague-tier bitmap geometry (AC-1 from SPEC_CONSOLIDATION_VAGUE_RECALL §7).
///
/// Verifies bit positions, accessor correctness, and the bitmap invariants
/// specified in cookbook §2.4.2 for the three new fields:
///   - is_vague (bit 20)
///   - represented_by_vague (bit 21)
///   - vague_level 2-bit sub-field (bits 22–23)
///
/// AC-1 asserts evaluator-exclusion correctness. The episodic-lane invariant
/// tested here is: the `.currentAndVague` default tier filter is transparent
/// for drawers with bit 21 clear, and excludes drawers with bit 21 set. Vague
/// items (bit 20 set, bit 21 clear) stay included alongside ordinary rows.
///
/// Pure value tests — no DrawerStore required.
@Suite("VagueTierBitmapTests — cookbook §2.4.2 bit geometry (AC-1)", .scratchDirectory)
struct VagueTierBitmapTests {}
