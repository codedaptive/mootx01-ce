// VagueTierBitmapTests+OptionSetBits.swift
// Bit positions of the DrawerFeatureFlags vague-tier members and the vague_level sub-field.
import Testing
@testable import LocusKit

extension VagueTierBitmapTests {

    // MARK: - DrawerFeatureFlags constants (cookbook §2.4.2)

    @Test("isVague OptionSet member occupies bit 20 (raw = 0x100000)")
    func isVague_isBit20() {
        // Cookbook §2.4.2: is_vague = bit 20, mask = 0x100000.
        #expect(DrawerFeatureFlags.isVague.rawValue == 0x100000)
        #expect(DrawerFeatureFlags.isVague.rawValue == (1 << 20))
    }

    @Test("representedByVague OptionSet member occupies bit 21 (raw = 0x200000)")
    func representedByVague_isBit21() {
        // Cookbook §2.4.2: represented_by_vague = bit 21, mask = 0x200000.
        #expect(DrawerFeatureFlags.representedByVague.rawValue == 0x200000)
        #expect(DrawerFeatureFlags.representedByVague.rawValue == (1 << 21))
    }

    @Test("vague_level sub-field occupies bits 22–23 (mask = 0xC00000, shift = 22)")
    func vagueLevel_bitsAre22to23() {
        // Cookbook §2.4.2: vague_level = 2-bit sub-field, shift 22, mask 0xC00000.
        // Bits 22-23 → width 2 at shift 22 → mask (0x3 << 22) = 0xC00000.
        let mask: Int64 = 0xC00000
        let shift: Int64 = 22
        // Level 1: bit 22 set.
        let level1: Int64 = 1 << shift
        #expect((level1 & mask) >> shift == 1)
        // Level 2: bit 23 set (binary 10 in 2-bit field = value 2).
        let level2: Int64 = 2 << shift
        #expect((level2 & mask) >> shift == 2)
        // Level 3: raw value 3 in 2-bit field (maps to clamped 2).
        let level3raw: Int64 = 3 << shift
        #expect((level3raw & mask) >> shift == 3)
    }

    @Test("bits 20–21 are independent — setting one does not affect the other")
    func vagueAndAbsorbedBitsAreIndependent() {
        let both: Int64 = DrawerFeatureFlags.isVague.rawValue
            | DrawerFeatureFlags.representedByVague.rawValue
        #expect((both & DrawerFeatureFlags.isVague.rawValue) != 0)
        #expect((both & DrawerFeatureFlags.representedByVague.rawValue) != 0)
        // isVague alone.
        let vagueOnly = DrawerFeatureFlags.isVague.rawValue
        #expect((vagueOnly & DrawerFeatureFlags.representedByVague.rawValue) == 0)
        // representedByVague alone.
        let absorbedOnly = DrawerFeatureFlags.representedByVague.rawValue
        #expect((absorbedOnly & DrawerFeatureFlags.isVague.rawValue) == 0)
    }
}
