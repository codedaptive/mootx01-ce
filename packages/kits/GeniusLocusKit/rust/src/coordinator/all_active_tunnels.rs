//! `EstateCoordinator::all_active_tunnels`: All non-tombstoned, non-retired tunnels across all
//! wings.

use super::*;

impl EstateCoordinator {
    /// All non-tombstoned, non-retired tunnels across all wings.
    ///
    /// OMEGA uses this to enumerate the active dreamed-tunnel population before
    /// applying its retire predicate (`isDreamed AND not reinforced`). Retired
    /// tunnels are excluded: a retired tunnel stays out of the active set until
    /// `write_dreamed_tunnels` revives it.
    /// Delegates to `Estate::all_active_tunnels()`, which filters on bit 13 in-memory
    /// (the StoragePredicate DSL cannot express bitmap comparisons).
    pub fn all_active_tunnels(
        &self,
        handle: &EstateHandle,
    ) -> Result<Vec<locus_kit::tunnel::Tunnel>, VerbDispatchError> {
        let estate = self.estate_for_verb(handle)?;
        estate.all_active_tunnels().map_err(|e| remap("allActiveTunnels", "", e).into())
    }
}
