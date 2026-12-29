import Foundation
import os
import PersistenceKit
import SubstrateKernel
import SubstrateLib
import SubstrateTypes

extension FactSourceRegrade {
    /// What one re-grade wrote: the facts whose access it re-derived, how many
    /// of them were accepted facts it moved to contested, and how many facts
    /// the floor held above a relaxation (`floorHeld`; LOCUSKIT_SPEC §
    /// FACT_SOURCE_REGRADE, Count; counted
    /// whether or not the fact was written).
    struct Outcome: Sendable, Equatable {
        var regraded = 0
        var demoted = 0
        var heldUp = 0

        /// The line the local store and the seam log after a re-grade, the
        /// three counts; nil when it demoted nothing and its floor held
        /// nothing up, which is not logged.
        var summary: String? {
            guard demoted > 0 || heldUp > 0 else { return nil }
            return "\(regraded) fact(s) re-graded, \(demoted) accepted fact(s) contested, "
                + "\(heldUp) fact(s) held at their filed-access floor"
        }
    }
}
