// MatrixT+ApplyPairTests.swift

import Testing
@testable import SubstrateTypes

extension MatrixTTests {

    @Test("applyPair creates the source×target cross product at the lag bucket")
    func applyPairCreatesCrossProduct() {
        var t = MatrixT()
        let a: [(field: UInt8, value: UInt8)] = [(0, 1), (5, 3)]
        let b: [(field: UInt8, value: UInt8)] = [(2, 0)]
        t.applyPair(delta: 1, rowAFieldValues: a, rowBFieldValues: b, lagMinutes: 10) // bucket 3
        #expect(t.entryCount == 2)
        #expect(t.count(CausalityKey(sourceField: 0, sourceValue: 1,
                                     targetField: 2, targetValue: 0, lagBucket: 3)) == 1)
        #expect(t.count(CausalityKey(sourceField: 5, sourceValue: 3,
                                     targetField: 2, targetValue: 0, lagBucket: 3)) == 1)
    }

    @Test("applyPair with an out-of-range lag is a no-op")
    func applyPairOutOfRangeIsNoop() {
        var t = MatrixT()
        let a: [(field: UInt8, value: UInt8)] = [(0, 1)]
        let b: [(field: UInt8, value: UInt8)] = [(2, 0)]
        t.applyPair(delta: 1, rowAFieldValues: a, rowBFieldValues: b, lagMinutes: 300)
        #expect(t.entryCount == 0)
        t.applyPair(delta: 1, rowAFieldValues: a, rowBFieldValues: b, lagMinutes: 0)
        #expect(t.entryCount == 0)
    }
}
