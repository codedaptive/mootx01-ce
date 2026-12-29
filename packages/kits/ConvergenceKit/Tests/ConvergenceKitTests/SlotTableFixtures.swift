// Shared test setup for the SlotTable tests: the fixed clock and the active and ghost DeviceSlot builders.
import Foundation
import ConvergenceKit
import SubstrateTypes

// MARK: - Test helpers

/// Returns a `@Sendable () -> Date` closure that always returns `date`.
func fixedClock(_ date: Date) -> @Sendable () -> Date { { date } }

/// Build a DeviceSlot with a non-zero lastActiveHLC at the given date (in millis).
func activeSlot(
    number: Int,
    lastActiveDate: Date,
    claimedAt: Date? = nil,
    epoch: Int64 = 1
) -> DeviceSlot {
    let millis = EpochMillis.from(lastActiveDate)
    return DeviceSlot(
        slot: number,
        epoch: epoch,
        deviceUUID: UUID(),
        lastActiveHLC: HLC(physicalTime: millis, logicalCount: 0, nodeID: Int32(number)),
        claimedAt: claimedAt ?? lastActiveDate
    )
}

/// Build a ghost DeviceSlot (lastActiveHLC == .zero, claimedAt as given).
func ghostSlot(number: Int, claimedAt: Date, epoch: Int64 = 1) -> DeviceSlot {
    DeviceSlot(
        slot: number,
        epoch: epoch,
        deviceUUID: UUID(),
        lastActiveHLC: HLC.zero,
        claimedAt: claimedAt
    )
}
