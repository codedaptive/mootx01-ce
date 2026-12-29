//! `impl FirstPartyRecallPolicy`: `NO_GRANT`, `new` and `restricted_by`.

use locus_kit::adjectives::AdjectiveSensitivity;

use super::super::FirstPartyRecallExportability;
use super::FirstPartyRecallPolicy;

impl FirstPartyRecallPolicy {
    /// Ordinary recall: elevated ceiling and no exportability filter.
    pub const NO_GRANT: FirstPartyRecallPolicy = FirstPartyRecallPolicy {
        maximum_sensitivity: AdjectiveSensitivity::Elevated,
        exportability: FirstPartyRecallExportability::Any,
    };

    pub fn new(maximum_sensitivity: AdjectiveSensitivity, exportability: FirstPartyRecallExportability) -> Self {
        FirstPartyRecallPolicy { maximum_sensitivity, exportability }
    }

    /// This session's policy narrowed by an authority's (`other`): the unlock
    /// one call receives. Twin of Swift `restricted(by:)`.
    ///
    /// An exportable-only session (the restricted LAN session) carries its own
    /// sensitivity cap, so it gets the lower of that cap and `other`'s; no grant
    /// lifts it. An unrestricted session (the owner's) holds `NO_GRANT`, which
    /// is a default rather than a ceiling it chose, so it takes `other`'s
    /// sensitivity. Exportability is `ExportableOnly` when either side asks for
    /// it. Sensitivity tiers are ordered by raw value (normal 0 < elevated 16 <
    /// restricted 32 < secret 48).
    ///
    /// No Rust lane calls it yet: the only lane, the manager session, is held
    /// at `NO_GRANT` whatever grant is live (R-363).
    pub fn restricted_by(&self, other: &FirstPartyRecallPolicy) -> FirstPartyRecallPolicy {
        let session_is_capped = self.exportability == FirstPartyRecallExportability::ExportableOnly;
        let maximum_sensitivity = if session_is_capped
            && self.maximum_sensitivity.raw_value() < other.maximum_sensitivity.raw_value()
        {
            self.maximum_sensitivity
        } else {
            other.maximum_sensitivity
        };
        let exportability = if session_is_capped || other.exportability == FirstPartyRecallExportability::ExportableOnly {
            FirstPartyRecallExportability::ExportableOnly
        } else {
            FirstPartyRecallExportability::Any
        };
        FirstPartyRecallPolicy { maximum_sensitivity, exportability }
    }
}
