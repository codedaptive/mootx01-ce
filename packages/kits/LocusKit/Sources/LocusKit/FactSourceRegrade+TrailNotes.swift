import Foundation
import os
import PersistenceKit
import SubstrateKernel
import SubstrateLib
import SubstrateTypes

extension FactSourceRegrade {
    /// Appended to the reason of a repair event (`LaxFactRegrade.backfill`)
    /// whose floor was read against the source today, because the source's
    /// audit trail does not give its access at filing
    /// (`sourceAccess(at:trail:today:)` returned nil) or the fact's `filedAt`
    /// does not read (`LaxFactRegrade.Counts.fellBack`). Such a floor carries
    /// bit 36 like any other; this note marks it so such floors can be found
    /// later (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Upgrade).
    static let floorReadTodayNote = "; floor read against the source today: the source's audit trail does not give its access at filing"

    /// The start of the note appended to the reason of a repair event
    /// (`LaxFactRegrade.backfill`) whose floor, read against the source at
    /// filing (`sourceAccess(at:trail:today:)`), leaves unfloored a field the
    /// reading against the source today would have floored (LOCUSKIT_SPEC §
    /// FACT_SOURCE_REGRADE, Upgrade).
    /// The cleared fields follow, named by `trailClearedFields(today:filing:)`
    /// and joined by `", "` (`trailClearedNote(_:)`). The repair trusts the
    /// estate's audit log here; this note lets a repair that floors every
    /// field stricter than either reading find these facts without
    /// re-reading the trail (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Upgrade).
    /// Never on the same event as
    /// `floorReadTodayNote`.
    static let trailClearedNotePrefix = "; floor fields cleared by the source's audit trail at filing: "

    /// The access fields a floor read against the source at filing (`filing`)
    /// clears from the floor read against the source today (`today`): each
    /// field `today` holds off its laxest value (`laxestAccess`) and `filing`
    /// holds at it, by name, in field order: `sensitivity` (bits 6-11),
    /// `exportability` (12-17), `trust` (18-23). Both are floors as the repair
    /// writes them (`stricterFields(_:than:)` then `withoutI22`), so the names
    /// match the floor written. A field that `filing` floors and `today` does
    /// not is added, not cleared, and is not named.
    static func trailClearedFields(today: Int64, filing: Int64) -> [String] {
        var cleared: [String] = []
        for (name, shift) in [("sensitivity", 6), ("exportability", 12), ("trust", 18)] {
            let lax = BitField.extractField(laxestAccess, shift: shift, width: 6)
            if BitField.extractField(today, shift: shift, width: 6) != lax,
               BitField.extractField(filing, shift: shift, width: 6) == lax {
                cleared.append(name)
            }
        }
        return cleared
    }

    /// The note for `fields` (`trailClearedFields(today:filing:)`):
    /// `trailClearedNotePrefix` then the names joined by `", "`.
    static func trailClearedNote(_ fields: [String]) -> String {
        trailClearedNotePrefix + fields.joined(separator: ", ")
    }
}
