// HTTPReadAPI+EngineFailureDetail.swift
//
// The detail an admin verb result (HTTPReadAPI's estate admin route) carries
// when the verb throws something other than an AdminError or a DecodingError:
// a GLK or storage failure, which is a host-side fault.

import Foundation

extension HTTPReadAPI {
    /// The detail of a GLK or storage failure an admin verb throws (a host-side
    /// fault, not an `AdminError`). For a `GeniusLocusKitError` it is the error's
    /// description; the Rust port matches it for every case the two ports share
    /// (the GLK error-text vectors pin them).
    static func engineFailureDetail(_ error: any Error) -> String {
        "estate operation failed: \(error)"
    }
}
