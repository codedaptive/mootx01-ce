// ResidentMemoryLedger.swift
//
// The one process-wide ledger for resident index memory (PERSISTENCEKIT_SPEC
// I-22a).

import Foundation
import Synchronization

/// One process-wide ledger of resident index memory with one shared cap.
///
/// A resident server can mount several estates, each with its own stores. If
/// every store measured itself against a fraction of RAM, N estates could
/// together claim N times that fraction. Stores that charge
/// `ResidentMemoryLedger.shared` before they hold an index in heap together hold
/// at most its cap: the ledger refuses a charge that would take the process total
/// past it. No PersistenceKit type charges it; SynapseKit's `VectorStore` charges
/// it for each per-model float index before holding the index in heap.
///
/// Charges are keyed by `(owner, key)`: the owner names the store (for example
/// an estate UUID plus a store name) and the key names the thing held (for
/// example a model id). Re-reserving a key replaces its charge rather than
/// adding to it, so a caller that rebuilds an index does not double-count it.
/// Owners and keys compare by their UTF-8 bytes, not by Unicode canonical
/// equivalence: a key is the same key only when its bytes are.
///
/// The ledger is synchronous and lock-guarded rather than an actor so a caller
/// already isolated to its own actor can check and charge in one step without
/// a suspension point between the check and the charge.
public final class ResidentMemoryLedger: Sendable {

    /// The one ledger for this process.
    ///
    /// Its cap starts at `.systemFraction(0.25)` of this host's physical memory:
    /// a quarter of RAM is the largest share one subsystem's caches may claim
    /// while the process stays healthy (see `ResidentIndexBudget.systemFraction`).
    /// A host changes it once at startup with `configure(budget:physicalMemoryBytes:)`.
    public static let shared = ResidentMemoryLedger(
        budget: .systemFraction(0.25),
        physicalMemoryBytes: ProcessInfo.processInfo.physicalMemory
    )

    /// Owner and key as UTF-8 bytes: bytewise equality.
    struct ChargeKey: Hashable {
        let owner: [UInt8]
        let key: [UInt8]
        init(owner: String, key: String) {
            self.owner = Array(owner.utf8)
            self.key = Array(key.utf8)
        }
    }

    struct State {
        /// `nil` means no cap: `.unbounded`, or `.systemFraction` on a host
        /// whose physical memory could not be detected.
        var ceiling: Int?
        var charges: [ChargeKey: Int] = [:]
        var refusals: Int = 0

        /// Sum of the charges that satisfy `include`, saturated at `Int.max`.
        /// Totals are summed on demand rather than kept as a running sum: a
        /// saturated running sum cannot be decremented exactly, and the charge
        /// map holds one entry per resident index, so it stays small.
        func total(where include: (ChargeKey) -> Bool = { _ in true }) -> Int {
            charges.reduce(0) { include($1.key) ? Self.saturatingAdd($0, $1.value) : $0 }
        }

        /// Sum of the charges that satisfy `include`, or `nil` when it overflows
        /// `Int`. Admission uses this so an overflowing total is never read as
        /// the saturated `Int.max` and admitted at a maximal cap.
        func checkedTotal(where include: (ChargeKey) -> Bool) -> Int? {
            var sum = 0
            for (k, v) in charges where include(k) {
                let (next, overflow) = sum.addingReportingOverflow(v)
                if overflow { return nil }
                sum = next
            }
            return sum
        }

        static func saturatingAdd(_ a: Int, _ b: Int) -> Int {
            let (sum, overflow) = a.addingReportingOverflow(b)
            return overflow ? Int.max : sum
        }
    }

    let state: Mutex<State>

    /// Create a ledger whose cap is `budget` resolved against `physicalMemoryBytes`.
    ///
    /// Production code uses `shared`; separate instances exist so tests can
    /// assert exact numbers without touching the process-global ledger.
    ///
    /// - Parameters:
    ///   - budget: the cap, resolved with `ResidentIndexBudget.resolveCeiling`.
    ///   - physicalMemoryBytes: the host's physical memory; `0` means undetectable.
    public init(budget: ResidentIndexBudget, physicalMemoryBytes: UInt64) {
        state = Mutex(State(ceiling: budget.resolveCeiling(physicalMemoryBytes: physicalMemoryBytes)))
    }
}
