import Foundation
import MootProductIdentity
import OSLog
import GeniusLocusKit
import LocusKit

// VaultBridge.recordDroppedFields, the zero-loss (C-13) accounting of dropped NoteIR fields.
extension VaultBridge {

    // MARK: - Zero-loss accounting (C-13)

    /// Record which of an imported note's `NoteIR` fields did NOT ride
    /// into the substrate, per the zero-loss invariant C-13: a dropped
    /// field is recorded in the `ImportReport`, never silent.
    ///
    /// All structured `NoteIR` fields land in the substrate:
    ///   - content → drawer content
    ///   - room (full hierarchy via pathComponents) → drawer room
    ///   - frontmatter-carried provenance → drawer capture frame fields
    ///   - links → `.references` tunnels
    ///   - origin date → drawer eventTime
    ///   - feature flags → drawer featureFlags bitmap
    ///   - facts → KG facts (subject/predicate/object)
    ///   - scope entries → KG facts (subject "scope:<key>")
    ///   - tags → KG facts (subject "tag:<t>", predicate "tagged")
    ///   - kind (when != "note") → KG fact (subject "record:kind")
    ///
    /// This method reports nothing for the current mapping. The `fieldsDropped`
    /// dictionary stays in the public API for future additions and for any
    /// adapter that introduces genuinely unmappable fields.
    func recordDroppedFields(of note: NoteIR, in report: inout ImportReport) {
        // Every field lands in the substrate; nothing to record for the current mapping.
    }
}
