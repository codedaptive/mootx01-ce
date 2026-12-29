// ClosedEstateLine.swift
//
// The line `mootx01 drain` and `mootx01 dream` print when a GLK call answers
// that the estate's handle is not in the kit's registry (GLK B-2: the estate
// closed under the command). It replaces the generic "warning … continuing"
// line for that one error, since continuing against a closed estate cannot
// succeed: the user is told to run the command again. The Rust twin is
// rust/src/commands/closed_estate_line.rs, with the same text.

import GeniusLocusKit

/// The closed-estate line for a failed step, or nil for any other error.
enum ClosedEstateLine {
    /// "mootx01 <command>: ✗ <step> failed: <error description> — run
    /// `mootx01 <command>` to retry" when `error` is
    /// `GeniusLocusKitError.estateNotOpen`; nil otherwise, so the caller
    /// prints its own warning.
    static func line(command: String, step: String, error: any Error) -> String? {
        guard case .estateNotOpen? = error as? GeniusLocusKitError else { return nil }
        return "mootx01 \(command): ✗ \(step) failed: \(error) — run `mootx01 \(command)` to retry"
    }
}
