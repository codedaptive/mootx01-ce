// ServeResidency.swift
//
// The operator's MOOTX01_RESIDENCY value, parsed once when `mootx01 serve`
// starts. The parse yields three things: the residency hint, the resident-index
// budget, and the refusal line the operator must see when the value was not
// accepted. ServeCommand logs that line and applies the budget to the
// process-wide ResidentMemoryLedger. This type neither logs nor touches the
// ledger's global; it parses, and `apply` (ServeResidency+Apply.swift) configures a given ledger.
//
// Why the budget goes to the ledger: there is no per-estate cap, only the one
// process-wide cap of ResidentMemoryLedger.shared, which SynapseKit's VectorStore
// charges for float-index admission. EstateConfiguration carries no budget.
//
// The Rust port carries the same grammar and the same refusal text in
// apps/mootx01/rust/src/commands/serve/serve_residency.rs (ServeResidency). Both ports must
// accept and refuse the same values; the vectors live in
// Tests/MootInstallerCoreTests/ServeResidencyTests.swift and
// apps/mootx01/rust/tests/serve_residency/ (parse_*.rs).

import PersistenceKit

/// The parsed `MOOTX01_RESIDENCY` posture for one `mootx01 serve` start.
///
/// Grammar (case-insensitive; the value is not trimmed):
///
///   unset, "", or "ram"  — ram-resident, default budget (25% of physical RAM).
///   "disk"               — disk-backed; no float-lane index held in heap.
///                          The budget stays at the default: the ledger is
///                          process-wide and other stores may still charge it.
///   "ram:<N>mb"          — ram-resident, explicit ceiling of N mebibytes.
///                          N must be a positive integer whose byte count fits
///                          in Int (`Int.max`), the same bound the Rust port uses.
///   "ram:<N>gb"          — ram-resident, explicit ceiling of N gibibytes, same bound.
///   "ram:<N>%"           — ram-resident, ceiling of N percent of physical RAM.
///                          N must be a positive integer from 1 to 100 inclusive.
///   "ram:unbounded"      — ram-resident, no admission bound.
///
/// A value that matches none of these, or that is out of range, is refused. A
/// refused value parses to ram-resident with the default 25% budget and carries
/// a `warning` that names the value as the operator typed it. Silent fallback is
/// not acceptable: an operator who mistypes a ceiling must not believe a cap is
/// in force when it is not.
public struct ServeResidency: Sendable, Equatable {
    /// Whether indexes are held in heap between queries or loaded from the
    /// durable store on demand.
    public let hint: ResidencyHint

    /// The ceiling the shared ledger is configured with.
    public let budget: ResidentIndexBudget

    /// The operator-facing refusal line when the value was not accepted, and
    /// `nil` when it was. The caller logs it; this type does not.
    public let warning: String?

    /// Parse the operator's `MOOTX01_RESIDENCY` value. Pure: the same input
    /// always gives the same result, and nothing is logged.
    ///
    /// - Parameter rawValue: the environment value as read, `""` when unset.
    /// - Returns: the accepted posture, or the default posture with a `warning`
    ///   when the value was refused.
    public static func parse(rawValue: String) -> ServeResidency {
        let lowered = rawValue.lowercased()

        // Disk-backed: exact match. The budget is irrelevant when no index is
        // loaded into RAM, but carry the default to keep the type consistent.
        if lowered == "disk" {
            return ServeResidency(hint: .diskBacked, budget: .systemFraction(0.25), warning: nil)
        }

        // Plain "ram" or unset: ram-resident with the 25% default budget.
        if lowered.isEmpty || lowered == "ram" {
            return ServeResidency(hint: .ramResident, budget: .systemFraction(0.25), warning: nil)
        }

        // All remaining valid values begin with the "ram:" prefix.
        guard lowered.hasPrefix("ram:") else {
            return refused(
                "mootx01 serve: MOOTX01_RESIDENCY='\(rawValue)' is not recognised; "
                + "expected one of: disk, ram, ram:<N>mb, ram:<N>gb, ram:<N>%, ram:unbounded. "
                + "Falling back to ram-resident with the default 25% budget.")
        }

        let suffix = String(lowered.dropFirst("ram:".count))

        // Explicit opt-out of the admission bound.
        if suffix == "unbounded" {
            return ServeResidency(hint: .ramResident, budget: .unbounded, warning: nil)
        }

        // Percentage ceiling: ram:<N>%
        if suffix.hasSuffix("%") {
            let numStr = String(suffix.dropLast())
            if let n = Int(numStr), n > 0, n <= 100 {
                return ServeResidency(
                    hint: .ramResident, budget: .systemFraction(Double(n) / 100.0), warning: nil)
            }
            return refused(
                "mootx01 serve: MOOTX01_RESIDENCY='\(rawValue)' has a malformed percentage "
                + "(must be a positive integer from 1 to 100); "
                + "falling back to ram-resident with the default 25% budget.")
        }

        // Mebibyte ceiling: ram:<N>mb  (1 MiB = 1,048,576 bytes)
        if suffix.hasSuffix("mb") {
            let numStr = String(suffix.dropLast(2))
            // `n * 1024 * 1024` TRAPS on overflow in Swift, and `n` comes straight
            // from operator-supplied environment text, so an absurd value such as
            // "ram:99999999999999999mb" would abort the daemon at startup. Use the
            // reporting multiply and treat an overflow as malformed input.
            if let n = Int(numStr), n > 0 {
                let (bytes, overflow) = n.multipliedReportingOverflow(by: 1024 * 1024)
                if !overflow {
                    return ServeResidency(hint: .ramResident, budget: .bytes(bytes), warning: nil)
                }
            }
            return refused(
                "mootx01 serve: MOOTX01_RESIDENCY='\(rawValue)' has a malformed mebibyte value "
                + "(must be a positive integer); "
                + "falling back to ram-resident with the default 25% budget.")
        }

        // Gibibyte ceiling: ram:<N>gb  (1 GiB = 1,073,741,824 bytes)
        if suffix.hasSuffix("gb") {
            let numStr = String(suffix.dropLast(2))
            // Same overflow guard as the mebibyte branch above: the multiply traps
            // on overflow and the operand is operator-supplied text.
            if let n = Int(numStr), n > 0 {
                let (bytes, overflow) = n.multipliedReportingOverflow(by: 1024 * 1024 * 1024)
                if !overflow {
                    return ServeResidency(hint: .ramResident, budget: .bytes(bytes), warning: nil)
                }
            }
            return refused(
                "mootx01 serve: MOOTX01_RESIDENCY='\(rawValue)' has a malformed gibibyte value "
                + "(must be a positive integer); "
                + "falling back to ram-resident with the default 25% budget.")
        }

        // Unrecognised suffix after "ram:".
        return refused(
            "mootx01 serve: MOOTX01_RESIDENCY='\(rawValue)' is not recognised; "
            + "expected one of: disk, ram, ram:<N>mb, ram:<N>gb, ram:<N>%, ram:unbounded. "
            + "Falling back to ram-resident with the default 25% budget.")
    }

    /// The default posture a refusal falls back to, carrying the refusal line.
    private static func refused(_ warning: String) -> ServeResidency {
        ServeResidency(hint: .ramResident, budget: .systemFraction(0.25), warning: warning)
    }
}
