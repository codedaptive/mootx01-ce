import Foundation
import os
import PersistenceKit
import SubstrateKernel
import SubstrateLib
import SubstrateTypes

extension LaxFactRegrade {
    /// What one run of the repair did. Counts only: the repair reports no row
    /// content.
    public struct Counts: Sendable, Equatable {
        /// Facts written: raised to the stricter of their floor and their
        /// source, with only their floor recorded, or with a stored whole floor
        /// marked per field when their source is empty or absent.
        public var regraded = 0
        /// Written facts whose floor was read against their source's access
        /// today because the source's audit trail does not give its access at
        /// filing (`FactSourceRegrade.sourceAccess(at:trail:today:)` returned
        /// nil: an empty trail, an access change with no audit event, an event
        /// that does not start where the one before left off, or a first event
        /// with before-bitmaps after the filing) or the fact has no readable
        /// `filedAt`. Each such write's event reason carries
        /// `FactSourceRegrade.floorReadTodayNote`, so these floors can be found
        /// later. Only written facts are
        /// counted, the floors this run recorded, so a second run, which writes
        /// nothing, counts none. Source-less marks never count here. A
        /// source-held fact left unwritten is equal to its source today or
        /// already has its per-field floor recorded.
        public var fellBack = 0
        /// Written facts whose floor, read against the source at filing,
        /// clears a field the reading against the source today would have
        /// floored (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Upgrade). Each such write's event reason carries
        /// `FactSourceRegrade.trailClearedNote(_:)`, naming the fields. Never
        /// counted with `fellBack`: a floor read today clears nothing.
        public var trailCleared = 0
        /// The fields those facts' notes name, summed over the facts.
        public var trailClearedFields = 0
        /// Counts of one run; zero by default.
        public init(regraded: Int = 0, fellBack: Int = 0, trailCleared: Int = 0, trailClearedFields: Int = 0) {
            self.regraded = regraded
            self.fellBack = fellBack
            self.trailCleared = trailCleared
            self.trailClearedFields = trailClearedFields
        }
    }
}
