import Testing
import ConvergenceKit
import PersistenceKit
import SubstrateTypes

@Suite struct FieldLWWMergeS306Tests {
    private func clock(_ physical: Int64) -> PackedHLC {
        PackedHLC(HLC(physicalTime: physical, logicalCount: 0, nodeID: 1))
    }

    @Test func merge_unmapped_column_with_local_hlc_not_applied() {
        let local = clock(20)
        let result = FieldLWWMerge.merge(
            incomingValues: ["x": .text("stale"), "y": .text("new")],
            incomingColumnHLCs: ColumnHLCMap(entries: ["y": clock(30)]),
            incomingRowHLC: clock(30),
            localColumnHLCs: ColumnHLCMap(entries: ["x": local, "y": clock(10)])
        )
        #expect(result.columnsToApply["x"] == nil)
        #expect(result.columnsToApply["y"] == .text("new"))
        #expect(result.updatedColumnHLCs.entries["x"] == local)
    }

    @Test func merge_mapped_column_applies_iff_newer_or_equal() {
        let local = clock(20)
        for (incoming, applies) in [(clock(10), false), (clock(20), true), (clock(30), true)] {
            let result = FieldLWWMerge.merge(
                incomingValues: ["x": .text("incoming")],
                incomingColumnHLCs: ColumnHLCMap(entries: ["x": incoming]),
                incomingRowHLC: clock(40),
                localColumnHLCs: ColumnHLCMap(entries: ["x": local])
            )
            #expect((result.columnsToApply["x"] != nil) == applies)
            #expect(result.updatedColumnHLCs.entries["x"] == (applies ? incoming : local))
        }
    }

    @Test func merge_unmapped_column_without_local_hlc_applied_and_unstamped() {
        let result = FieldLWWMerge.merge(
            incomingValues: ["x": .text("whole"), "y": .text("changed")],
            incomingColumnHLCs: ColumnHLCMap(entries: ["y": clock(30)]),
            incomingRowHLC: clock(30),
            localColumnHLCs: ColumnHLCMap()
        )
        #expect(result.columnsToApply["x"] == .text("whole"))
        #expect(result.columnsToApply["y"] == .text("changed"))
        #expect(result.updatedColumnHLCs.entries == ["y": clock(30)])
    }

    @Test func merge_omitted_map_is_row_grain() {
        let result = FieldLWWMerge.merge(
            incomingValues: ["older": .text("accept"), "newer": .text("reject")],
            incomingColumnHLCs: nil,
            incomingRowHLC: clock(20),
            localColumnHLCs: ColumnHLCMap(entries: ["older": clock(10), "newer": clock(30)])
        )
        #expect(result.columnsToApply["older"] == .text("accept"))
        #expect(result.columnsToApply["newer"] == nil)
        #expect(result.updatedColumnHLCs.entries == ["older": clock(20), "newer": clock(30)])
    }

    @Test func merge_present_empty_map_applies_no_stamped_column() {
        let local = clock(20)
        let result = FieldLWWMerge.merge(
            incomingValues: ["x": .text("stale"), "y": .text("first")],
            incomingColumnHLCs: ColumnHLCMap(),
            incomingRowHLC: clock(30),
            localColumnHLCs: ColumnHLCMap(entries: ["x": local])
        )
        #expect(result.columnsToApply["x"] == nil)
        #expect(result.columnsToApply["y"] == .text("first"))
        #expect(result.updatedColumnHLCs.entries == ["x": local])
    }
}
