// MatrixO+ApplyRowTests.swift

import Testing
@testable import SubstrateTypes

extension MatrixOTests {

    @Test("applyRow creates the full ordered-pair cross product (incl. diagonal)")
    func applyRowDiagonalAndPairs() {
        var o = MatrixO()
        let pairs: [(field: UInt8, value: UInt8)] = [(0, 1), (5, 3)]
        o.applyRow(delta: 1, fieldValues: pairs)
        // Four cells: (0,1)x(0,1), (0,1)x(5,3), (5,3)x(0,1), (5,3)x(5,3).
        #expect(o.entryCount == 4)
        #expect(o.count(CooccurrenceKey(fieldI: 0, valueI: 1, fieldJ: 0, valueJ: 1)) == 1)
        #expect(o.count(CooccurrenceKey(fieldI: 0, valueI: 1, fieldJ: 5, valueJ: 3)) == 1)
        #expect(o.count(CooccurrenceKey(fieldI: 5, valueI: 3, fieldJ: 0, valueJ: 1)) == 1)
        #expect(o.count(CooccurrenceKey(fieldI: 5, valueI: 3, fieldJ: 5, valueJ: 3)) == 1)
    }

    @Test("applyRow(+1) then applyRow(-1) clears the matrix")
    func applyRowInverseClears() {
        var o = MatrixO()
        let pairs: [(field: UInt8, value: UInt8)] = [(0, 1), (5, 3)]
        o.applyRow(delta: 1, fieldValues: pairs)
        o.applyRow(delta: -1, fieldValues: pairs)
        #expect(o.entryCount == 0)
        #expect(o.totalCount == 0)
    }
}
