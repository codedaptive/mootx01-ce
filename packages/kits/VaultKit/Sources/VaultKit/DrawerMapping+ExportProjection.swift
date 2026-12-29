import Foundation
import GeniusLocusKit
import LocusKit

// DrawerMapping.ExportProjection, the notes an export projects plus its per-tier exclusion counts.
extension DrawerMapping {

    // MARK: - Export: estate → IR

    /// The notes an export projects plus the per-tier exclusion counts the
    /// data-movement privacy tiers bulk-channel rules produced. Drawer exclusions
    /// are counted (zero-loss reporting symmetry with C-13); KG facts dropped by
    /// the tier rules are not.
    public struct ExportProjection: Sendable {
        /// Drawers that passed the scope filters AND the tier rules,
        /// projected to `NoteIR`.
        public var notes: [NoteIR]
        /// Secret-tier drawers the scope filters admitted but the bulk
        /// channel excluded. Secret never rides bulk export, under any
        /// scope.
        public var excludedSecretTier: Int
        /// Private-tier (`.restricted`) drawers the scope filters admitted
        /// but the bulk channel excluded because the scope does not carry
        /// the explicit private-tier opt-in (`includesPrivateTier`).
        public var excludedPrivateTier: Int
        /// Each exported note's lineage (its `mootID`) to the `id` of the drawer
        /// row it was rendered from. Should two exported rows share a lineage,
        /// the first in recall order is kept.
        public var drawerIDByLineage: [UUID: String]
    }
}
