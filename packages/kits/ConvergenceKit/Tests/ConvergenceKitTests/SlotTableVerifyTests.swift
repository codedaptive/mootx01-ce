import Testing
import Foundation
import ConvergenceKit
import SubstrateTypes

// MARK: - Verify tests

@Suite("SlotTable: epoch fencing via verify()")
struct SlotTableVerifyTests {

    @Test("matching epoch returns .current")
    func matchingEpoch() {
        let slot = DeviceSlot(slot: 5, epoch: 3, deviceUUID: UUID(),
                              lastActiveHLC: HLC(physicalTime: 1_000, logicalCount: 0, nodeID: 5),
                              claimedAt: Date())
        let table = SlotTable(slots: [slot])
        #expect(table.verify(slot: 5, epoch: 3) == .current)
    }

    @Test("different epoch returns .superseded")
    func differentEpoch() {
        let slot = DeviceSlot(slot: 5, epoch: 4, deviceUUID: UUID(),
                              lastActiveHLC: HLC(physicalTime: 1_000, logicalCount: 0, nodeID: 5),
                              claimedAt: Date())
        let table = SlotTable(slots: [slot])
        // We hold epoch 3, registry shows 4 → we were evicted
        #expect(table.verify(slot: 5, epoch: 3) == .superseded)
    }

    @Test("absent slot returns .current (provisional claim uncontested)")
    func absentSlot() {
        let table = SlotTable(slots: [])
        // Slot not in registry — local provisional claim stands pending CloudKit CAS
        #expect(table.verify(slot: 7, epoch: 1) == .current)
    }

    @Test("verify for different slot number is unaffected")
    func differentSlotNumber() {
        let slot = DeviceSlot(slot: 10, epoch: 2, deviceUUID: UUID(),
                              lastActiveHLC: HLC(physicalTime: 500, logicalCount: 0, nodeID: 10),
                              claimedAt: Date())
        let table = SlotTable(slots: [slot])
        // Querying slot 11 which is absent → .current
        #expect(table.verify(slot: 11, epoch: 2) == .current)
        // Querying slot 10 with matching epoch → .current
        #expect(table.verify(slot: 10, epoch: 2) == .current)
    }
}
