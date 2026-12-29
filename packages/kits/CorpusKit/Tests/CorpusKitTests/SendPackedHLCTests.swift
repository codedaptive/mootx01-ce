import SubstrateTypes
import Testing
@testable import CorpusKit

@Suite("Send packed HLC")
struct SendPackedHLCTests {
    @Test func sendPackedHLCCarriesANegativeGeneratorLogical() throws {
        var generator = HLCGenerator(nodeID: 1, lastPhysical: 10, lastLogical: -5)
        #expect(try sendPackedHLC(&generator, now: 0) == HLC(physicalTime: 11, logicalCount: 0, nodeID: 1))
        #expect(try sendPackedHLC(&generator, now: 0) == HLC(physicalTime: 11, logicalCount: 1, nodeID: 1))
    }
}
