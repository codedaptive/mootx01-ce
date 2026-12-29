import Testing
import Foundation
import ConvergenceKit
import SubstrateTypes

// MARK: - DeviceSlot model test

@Suite("DeviceSlot model")
struct DeviceSlotTests {

    @Test("HLC.zero is the sentinel for never-heartbeated slots")
    func hlcZeroSentinel() {
        let slot = ghostSlot(number: 5, claimedAt: Date())
        #expect(slot.lastActiveHLC == HLC.zero)
    }

    @Test("slot range 1...15 is accepted")
    func validSlotRange() {
        let now = Date()
        let millis = EpochMillis.from(now)
        for i in 1...15 {
            let s = DeviceSlot(slot: i, epoch: 1, deviceUUID: UUID(),
                               lastActiveHLC: HLC(physicalTime: millis, logicalCount: 0, nodeID: Int32(i)),
                               claimedAt: now)
            #expect(s.slot == i)
        }
    }
}
