use crate::migration_ranking::DisqualifiedCore;

use super::disqualification_reason;

impl DisqualifiedCore {
    /// The reason text for this disqualification, built from `lost_concepts` on
    /// each call. It is not stored, so it cannot drift from the list it names.
    pub fn reason(&self) -> String {
        disqualification_reason(&self.lost_concepts)
    }
}
