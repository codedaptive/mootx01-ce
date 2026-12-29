import SubstrateTypes
import Testing
@testable import CorpusKit

@Suite("Send HLC")
struct SendHLCTests {
    @Test func sendHLCRefusesAtTheTopAndKeepsTheGenerator() {
        var generator = HLCGenerator(nodeID: 1, lastPhysical: Int64.max, lastLogical: Int32.max)
        #expect(throws: CorpusKitError.counterExhausted) {
            try sendHLC(&generator, now: 1000)
        }
        #expect(generator.currentTime() == HLC(physicalTime: Int64.max, logicalCount: Int32.max, nodeID: 1))
        #expect(throws: CorpusKitError.counterExhausted) {
            try sendHLC(&generator, now: 1000)
        }
        #expect(generator.currentTime() == HLC(physicalTime: Int64.max, logicalCount: Int32.max, nodeID: 1))
    }

    @Test func sendHLCReturnsTheGeneratorStamp() throws {
        var generator = HLCGenerator(nodeID: 1, lastPhysical: 1000, lastLogical: 5)
        #expect(try sendHLC(&generator, now: 1000) == HLC(physicalTime: 1000, logicalCount: 6, nodeID: 1))
        #expect(try sendHLC(&generator, now: 2000) == HLC(physicalTime: 2000, logicalCount: 0, nodeID: 1))

        var atLogicalMax = HLCGenerator(nodeID: 1, lastPhysical: 10, lastLogical: Int32.max)
        #expect(try sendHLC(&atLogicalMax, now: 0) == HLC(physicalTime: 11, logicalCount: 0, nodeID: 1))
    }
}
