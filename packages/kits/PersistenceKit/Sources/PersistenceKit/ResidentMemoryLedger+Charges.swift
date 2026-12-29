// ResidentMemoryLedger+Charges.swift
//
// Charging and releasing memory against the ledger.

import Foundation
import Synchronization

extension ResidentMemoryLedger {
    /// Charge `bytes` to `(owner, key)` if the process total stays within the cap.
    ///
    /// The total after the charge counts `bytes` in place of any charge
    /// `(owner, key)` already holds. The charge is admitted when no cap applies
    /// or that total is at most the cap. A total that overflows `Int` exceeds
    /// any cap. Otherwise nothing changes, the refusal is counted, and the
    /// caller must not hold the memory and chooses its own fallback.
    ///
    /// - Parameters:
    ///   - owner: who holds the memory, unique per store in the process.
    ///   - key: what the memory is for, unique within the owner.
    ///   - bytes: the projected footprint. A negative value charges zero (the
    ///     Rust port's `u64` cannot hold one).
    /// - Returns: `true` when admitted and charged, `false` when refused.
    public func reserve(owner: String, key: String, bytes: Int) -> Bool {
        let charge = max(0, bytes)
        let chargeKey = ChargeKey(owner: owner, key: key)
        return state.withLock { s in
            if let cap = s.ceiling {
                let others = s.checkedTotal { $0 != chargeKey }
                let total = others.flatMap { o -> Int? in
                    let (sum, overflow) = o.addingReportingOverflow(charge)
                    return overflow ? nil : sum
                }
                if total.map({ $0 > cap }) ?? true {
                    s.refusals += 1
                    return false
                }
            }
            s.charges[chargeKey] = charge
            return true
        }
    }

    /// Credit back the charge held by `(owner, key)`. Releasing a key that holds
    /// no charge does nothing.
    ///
    /// - Parameters:
    ///   - owner: the owner that made the charge.
    ///   - key: the key it was charged under.
    public func release(owner: String, key: String) {
        _ = state.withLock { $0.charges.removeValue(forKey: ChargeKey(owner: owner, key: key)) }
    }

    /// Credit back every charge held by `owner`, for example when a store
    /// evicts all its indexes or closes.
    ///
    /// - Parameter owner: the owner whose charges to release.
    public func releaseAll(owner: String) {
        let ownerBytes = Array(owner.utf8)
        state.withLock { s in
            s.charges = s.charges.filter { $0.key.owner != ownerBytes }
        }
    }
}
