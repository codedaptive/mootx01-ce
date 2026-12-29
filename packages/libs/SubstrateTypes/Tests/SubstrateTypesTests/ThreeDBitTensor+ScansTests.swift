// ThreeDBitTensor+ScansTests.swift

import Testing
@testable import SubstrateTypes

extension ThreeDBitTensorTests {

    @Test("scanFieldEquals + enumerateMatches finds exactly the matching rows")
    func scanFieldEquals() {
        var t = ThreeDBitTensor(rowCount: 10)
        t.setValue(row: 2, field: 7, value: 33)
        t.setValue(row: 5, field: 7, value: 33)
        t.setValue(row: 8, field: 7, value: 7)   // different value
        let mask = t.scanFieldEquals(field: 7, value: 33)
        #expect(t.enumerateMatches(mask) == [2, 5])
    }

    @Test("a scan for a value present in no row matches nothing")
    func scanNoMatch() {
        var t = ThreeDBitTensor(rowCount: 4)
        t.setValue(row: 0, field: 0, value: 1)
        let mask = t.scanFieldEquals(field: 0, value: 63)
        #expect(t.enumerateMatches(mask).isEmpty)
    }

    /// A scan mask holds one bit per row, packed into ceil(row_count / 8) bytes.
    @Test("scan mask byte lengths for small row counts")
    func scanMaskByteLengthsForSmallRowCounts() {
        for rows in [1, 2, 3, 8] {
            let t = ThreeDBitTensor(rowCount: rows)
            #expect(t.scanFieldEquals(field: 0, value: 0).count == 1, "rows = \(rows)")
        }
    }
}
