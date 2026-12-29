// ResidentMemoryLedger+Cap.swift
//
// The ledger's cap and what is charged against it.

import Foundation
import Synchronization

extension ResidentMemoryLedger {
    /// Replace the cap. Live charges stay; while they exceed a lowered cap a
    /// charge is admitted only if it brings the total within the cap, so a
    /// zero-byte charge under a new key is refused.
    ///
    /// - Parameters:
    ///   - budget: the new cap, resolved with `ResidentIndexBudget.resolveCeiling`.
    ///   - physicalMemoryBytes: the host's physical memory; `0` means undetectable.
    public func configure(budget: ResidentIndexBudget, physicalMemoryBytes: UInt64) {
        let ceiling = budget.resolveCeiling(physicalMemoryBytes: physicalMemoryBytes)
        state.withLock { $0.ceiling = ceiling }
    }

    /// The shared cap in bytes, or `nil` when no cap applies.
    public var ceilingBytes: Int? {
        state.withLock { $0.ceiling }
    }

    /// Bytes currently charged by every owner together, saturated at `Int.max`.
    public var reservedBytes: Int {
        state.withLock { $0.total() }
    }

    /// How many charges this ledger has refused since it was created.
    public var refusalCount: Int {
        state.withLock { $0.refusals }
    }

    /// Bytes currently charged by `owner`, saturated at `Int.max`.
    ///
    /// - Parameter owner: the owner whose charges to sum.
    public func reservedBytes(owner: String) -> Int {
        let ownerBytes = Array(owner.utf8)
        return state.withLock { $0.total { $0.owner == ownerBytes } }
    }
}
