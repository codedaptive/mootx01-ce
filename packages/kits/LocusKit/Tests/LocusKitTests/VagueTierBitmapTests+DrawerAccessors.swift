// VagueTierBitmapTests+DrawerAccessors.swift
// Drawer.isVague, Drawer.representedByVague and Drawer.vagueLevel read their bits from operationalBitmap.
import Foundation
import Testing
@testable import LocusKit

extension VagueTierBitmapTests {

    // MARK: - Drawer computed accessors (cookbook §2.4.2)

    @Test("Drawer.isVague reads bit 20 correctly")
    func drawerIsVague_decodesBit20() {
        let d = makeDrawer(opBitmap: DrawerFeatureFlags.isVague.rawValue)
        #expect(d.isVague == true)
        let n = makeDrawer(opBitmap: 0)
        #expect(n.isVague == false)
    }

    @Test("Drawer.representedByVague reads bit 21 correctly")
    func drawerRepresentedByVague_decodesBit21() {
        let d = makeDrawer(opBitmap: DrawerFeatureFlags.representedByVague.rawValue)
        #expect(d.representedByVague == true)
        let n = makeDrawer(opBitmap: 0)
        #expect(n.representedByVague == false)
    }

    @Test("Drawer.vagueLevel reads bits 22–23 correctly for levels 0–3 and clamps 3→2")
    func drawerVagueLevel_extractsAndClamps() {
        let shift = 22
        // Level 0: bits 22-23 clear.
        #expect(makeDrawer(opBitmap: 0).vagueLevel == 0)
        // Level 1: bit 22 set.
        #expect(makeDrawer(opBitmap: Int64(1 << shift)).vagueLevel == 1)
        // Level 2: bits 22-23 set (raw = 2).
        #expect(makeDrawer(opBitmap: Int64(2 << shift)).vagueLevel == 2)
        // Level 3 (raw = 3): clamp to 2 per §5.4 cap invariant.
        #expect(makeDrawer(opBitmap: Int64(3 << shift)).vagueLevel == 2,
                "vagueLevel must clamp raw value 3 to 2 per §5.4 / D8")
    }

    @Test("All three fields can coexist in the same operationalBitmap without interference")
    func allVagueFieldsCoexist() {
        // is_vague=1, represented_by_vague=1, vague_level=1 in a single bitmap.
        let composite: Int64 = DrawerFeatureFlags.isVague.rawValue
            | DrawerFeatureFlags.representedByVague.rawValue
            | Int64(1 << 22)
        let d = makeDrawer(opBitmap: composite)
        #expect(d.isVague == true)
        #expect(d.representedByVague == true)
        #expect(d.vagueLevel == 1)
    }

    // MARK: - Helpers

    private func makeDrawer(opBitmap: Int64) -> Drawer {
        Drawer(
            id: UUID().uuidString,
            content: "vague tier test",
            parentNodeId: "test-parent",
            addedBy: "newton",
            filedAt: Date(timeIntervalSince1970: 1_000_000),
            embeddingModelID: "test-model-v1",
            operationalBitmap: opBitmap
        )
    }
}
