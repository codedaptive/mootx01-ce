import Testing
import ConvergenceKit

// MARK: - PackedHLC ordering

@Suite("PackedHLC.Comparable — lexicographic ordering")
struct PackedHLCOrderingTests {

    @Test("physicalTime dominates")
    func physicalTimeDominates() {
        let a = hlc(physical: 100, logical: 99, node: 255)
        let b = hlc(physical: 101, logical: 0,  node: 0)
        #expect(a < b)
        #expect(!(b < a))
    }

    @Test("logicalCount breaks physicalTime tie")
    func logicalCountBreaksTie() {
        let a = hlc(physical: 100, logical: 0, node: 255)
        let b = hlc(physical: 100, logical: 1, node: 0)
        #expect(a < b)
    }

    @Test("nodeID breaks full tie")
    func nodeIDBreaksTie() {
        let a = hlc(physical: 100, logical: 5, node: 1)
        let b = hlc(physical: 100, logical: 5, node: 2)
        #expect(a < b)
    }

    @Test("equal HLCs compare equal")
    func equalHLCs() {
        let a = hlc(physical: 100, logical: 5, node: 3)
        let b = hlc(physical: 100, logical: 5, node: 3)
        #expect(!(a < b))
        #expect(!(b < a))
        #expect(a == b)
    }
}
