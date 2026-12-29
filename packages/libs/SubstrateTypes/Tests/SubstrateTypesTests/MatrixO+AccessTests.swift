// MatrixO+AccessTests.swift

import Testing
@testable import SubstrateTypes

extension MatrixOTests {

    @Test("empty matrix reports zero counts and no entries")
    func emptyMatrixZeroCounts() {
        let o = MatrixO()
        #expect(o.count(CooccurrenceKey(fieldI: 0, valueI: 0, fieldJ: 0, valueJ: 0)) == 0)
        #expect(o.entryCount == 0)
    }
}
