// ResidentIndexBudget.swift
//
// The cap of the process-wide resident memory ledger.

import Foundation

/// The cap of the process-wide `ResidentMemoryLedger` (PERSISTENCEKIT_SPEC I-22a):
/// how much heap every store that charges the ledger may hold between them, across
/// every estate the process has mounted. There is no per-estate cap.
///
/// `ResidentMemoryLedger.init(budget:physicalMemoryBytes:)` and
/// `configure(budget:physicalMemoryBytes:)` resolve the budget to an optional byte
/// ceiling with `resolveCeiling(physicalMemoryBytes:)`. `nil` means no cap, and is
/// what `.systemFraction` resolves to when detection of physical RAM returns
/// nothing: an undetectable platform must not refuse every charge by guessing a
/// ceiling.
public enum ResidentIndexBudget: Sendable, Equatable {
    /// Ceiling = `fraction` × physical RAM. Must be in (0, 1].
    ///
    /// `ResidentMemoryLedger.shared` starts at `0.25`: a quarter of physical
    /// memory leaves headroom for the process's other claimants (the SQLite page
    /// cache, the binary-lane resident array, embedding-provider weights and, in
    /// the app target, the GUI), and is the largest share one subsystem's caches
    /// may claim while the process stays healthy.
    case systemFraction(Double)

    /// Explicit absolute ceiling in bytes. Useful in tests and tightly
    /// memory-constrained deployments.
    case bytes(Int)

    /// No cap: the ledger admits every charge regardless of the total.
    case unbounded

    /// Resolve this budget to an optional byte ceiling.
    ///
    /// - Parameter physicalMemoryBytes: the host's total physical memory in bytes.
    ///   Pass `ProcessInfo.processInfo.physicalMemory` at the call site; pass a
    ///   fixed value in tests so assertions are machine-independent.
    ///   A value of `0` means "undetectable". It affects `.systemFraction` ONLY,
    ///   which has nothing to take a fraction of; `.bytes` is an absolute ceiling
    ///   that does not depend on how much memory the host has, so it is still
    ///   honoured. Discarding an explicitly configured ceiling because RAM
    ///   detection failed would leave the operator with no cap at all — the
    ///   opposite of what they asked for.
    /// - Returns: the byte ceiling, or `nil` if no bound applies (`.unbounded`, or
    ///   `.systemFraction` on a host whose physical memory could not be detected).
    public func resolveCeiling(physicalMemoryBytes: UInt64) -> Int? {
        switch self {
        case .unbounded:
            return nil
        case let .bytes(n):
            // Absolute ceiling: independent of host memory, honoured even when
            // detection failed.
            //
            // Floored at 0 to match the Rust port, which stores this as a u64. Without
            // the floor a negative input would make `total + charge > cap` always true,
            // and the ledger would refuse every charge for the process's lifetime.
            // Zero admits nothing, so both ports behave identically.
            return max(0, n)
        case let .systemFraction(f):
            guard physicalMemoryBytes > 0 else {
                // Physical memory is undetectable, so there is no quantity to take
                // a fraction OF. Return nil (unbounded) rather than guessing: a
                // wrong guess would refuse every charge on an unknown platform,
                // which is worse than admitting without a bound.
                return nil
            }
            // Clamp the fraction to (0, 1] to guard against misconfiguration.
            // Both ports clamp identically, so they resolve the same
            // ceiling for the same inputs — the cross-port agreement contract.
            let clamped = max(1e-9, min(f, 1.0))
            let ceiling = Double(physicalMemoryBytes) * clamped
            // `Double(Int.max)` rounds UP to 2^63, which is NOT representable as
            // Int, so `Int(min(ceiling, Double(Int.max)))` traps at exactly that
            // boundary rather than clamping. Compare against 2^63 as a Double and
            // return Int.max explicitly. Unreachable on real hardware, but this is
            // a public API taking caller-supplied bytes, so it must not trap.
            let intMaxExclusive = 9_223_372_036_854_775_808.0  // 2^63, one past Int.max
            if ceiling >= intMaxExclusive { return Int.max }
            return Int(ceiling)
        }
    }
}
