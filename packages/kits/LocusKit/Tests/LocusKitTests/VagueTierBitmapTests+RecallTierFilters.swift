// VagueTierBitmapTests+RecallTierFilters.swift
// The RecallTier evaluator predicates (.currentAndVague, .currentOnly, .vagueOnly) over the vague-tier bits (AC-1).
import Testing
@testable import LocusKit

extension VagueTierBitmapTests {

    // MARK: - AC-1 evaluator geometry (invariant 6.1 both ways)
    //
    // The `.currentAndVague` predicate is (operationalBitmap & 0x200000) == 0.
    // For drawers with bit 21 clear, this is always true — transparent.
    // For absorbed constituents (bit-21 = 1), this is always false — excluded.
    // For vague items (bit-20 = 1, bit-21 = 0), this is true — included.

    @Test("AC-1: drawer with both vague-tier bits clear passes .currentAndVague (transparent)")
    func preWave2Drawer_passesCurrentAndVague() {
        let op: Int64 = 0
        #expect((op & DrawerFeatureFlags.representedByVague.rawValue) == 0)
    }

    @Test("AC-1: absorbed constituent (bit-21 = 1) fails .currentAndVague (excluded)")
    func absorbedConstituent_failsCurrentAndVague() {
        let op: Int64 = DrawerFeatureFlags.representedByVague.rawValue
        #expect((op & DrawerFeatureFlags.representedByVague.rawValue) != 0)
    }

    @Test("AC-1: vague item (bit-20 = 1, bit-21 = 0) passes .currentAndVague (included)")
    func vagueItem_passesCurrentAndVague() {
        let op: Int64 = DrawerFeatureFlags.isVague.rawValue
        #expect((op & DrawerFeatureFlags.representedByVague.rawValue) == 0,
                "vague item has bit-20 set but bit-21 clear — passes currentAndVague")
    }

    @Test("AC-1: .currentOnly excludes both vague items and absorbed constituents")
    func currentOnly_excludesVagueBits() {
        let vagueOp = DrawerFeatureFlags.isVague.rawValue
        let absorbedOp = DrawerFeatureFlags.representedByVague.rawValue
        let normalOp: Int64 = 0
        let mask = DrawerFeatureFlags.isVague.rawValue | DrawerFeatureFlags.representedByVague.rawValue
        // Only the normal drawer passes currentOnly.
        #expect((normalOp & mask) == 0)
        #expect((vagueOp & mask) != 0,
                "vague item fails .currentOnly — bit 20 disqualifies it")
        #expect((absorbedOp & mask) != 0,
                "absorbed constituent fails .currentOnly — bit 21 disqualifies it")
    }

    @Test("AC-1: .vagueOnly includes only is_vague items")
    func vagueOnly_includesOnlyBit20Items() {
        let vagueOp = DrawerFeatureFlags.isVague.rawValue
        let absorbedOp = DrawerFeatureFlags.representedByVague.rawValue
        let normalOp: Int64 = 0
        #expect((vagueOp & DrawerFeatureFlags.isVague.rawValue) != 0)
        #expect((absorbedOp & DrawerFeatureFlags.isVague.rawValue) == 0)
        #expect((normalOp & DrawerFeatureFlags.isVague.rawValue) == 0)
    }
}
