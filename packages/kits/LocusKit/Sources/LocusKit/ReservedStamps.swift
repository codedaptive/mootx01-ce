import Foundation
import os
import PersistenceKit
import SubstrateKernel
import SubstrateLib
import SubstrateTypes

/// HLC stamps reserved by an actor before a transaction closure, which
/// cannot reach the actor's generator. `DrawerStore` reserves one per event
/// a re-grade can append plus a margin; a cascade that needs more refuses,
/// and its transaction rolls back (the source's facts changed between the
/// count and the write).
final class ReservedStamps: @unchecked Sendable {
    // @unchecked: the array is only touched under `lock`.
    private let lock = OSAllocatedUnfairLock()
    private var stamps: [HLC]

    init(_ stamps: [HLC]) { self.stamps = stamps.reversed() }

    func next() throws -> HLC {
        try lock.withLock {
            guard let stamp = stamps.popLast() else {
                throw LocusKitError.invalidContent("source facts changed during re-grade; retry")
            }
            return stamp
        }
    }
}
