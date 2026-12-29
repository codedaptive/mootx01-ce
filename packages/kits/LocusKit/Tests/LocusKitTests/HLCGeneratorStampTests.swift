import SubstrateTypes
import Testing
@testable import LocusKit

struct HLCGeneratorStampTests {
    @Test(arguments: [Int64(0), Int64.max])
    func stampRefusesExhaustedCounter(now: Int64) {
        var generator = HLCGenerator(nodeID: 1, lastPhysical: .max, lastLogical: .max)
        #expect(throws: LocusKitError.hlcCounterExhausted) {
            try generator.stamp(now: now)
        }
    }
}
