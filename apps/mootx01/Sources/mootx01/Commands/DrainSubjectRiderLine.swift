// DrainSubjectRiderLine.swift
//
// The line `mootx01 drain` prints when enabling the Apple subject rider
// fails, and whether the finisher stops there. The rider is optional, so any
// error but one leaves the drain running without it. The one exception is
// `GeniusLocusKitError.estateNotOpen` (GLK B-2: the estate closed under the
// command): the later steps that read the registry would meet the same
// error, so the finisher prints the closed-estate line (ClosedEstateLine)
// and stops, as its other estate steps do.

import GeniusLocusKit

/// The subject rider's failure line for `mootx01 drain`.
enum DrainSubjectRiderLine {
    /// The closed-estate line with `estateClosed` true when `error` is
    /// `GeniusLocusKitError.estateNotOpen`, so the caller skips its remaining
    /// estate steps; otherwise the "subject rider unavailable — continuing
    /// without it" warning with `estateClosed` false, so the drain goes on.
    static func line(error: any Error) -> (text: String, estateClosed: Bool) {
        if let closed = ClosedEstateLine.line(command: "drain", step: "subject rider", error: error) {
            return (closed, true)
        }
        return ("mootx01 drain: subject rider unavailable — continuing without it (\(error))", false)
    }
}
