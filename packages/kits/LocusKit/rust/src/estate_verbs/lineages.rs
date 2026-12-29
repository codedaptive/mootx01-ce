use crate::error::LocusKitError;
use crate::estate::Estate;

impl Estate {
    /// Which of `lineage_ids` the estate already carries — any drawer row of
    /// any kind — by indexed lookup of only those lineages. Estate-level
    /// pass-through over `DrawerStore::occupied_lineage_ids`; GLK exposes it
    /// so VaultKit's JSON-import resume check costs O(records in the seed),
    /// not O(estate) (B-1).
    pub fn occupied_lineage_ids(
        &self,
        lineage_ids: &[uuid::Uuid],
    ) -> Result<crate::drawer_store::LineageOccupancy, LocusKitError> {
        self.store.occupied_lineage_ids(lineage_ids)
    }

    /// Every drawer row, fully hydrated, carrying one of `lineage_ids`, of
    /// any state. Estate-level pass-through over
    /// `DrawerStore::drawers_carrying_lineages`; GLK exposes it so VaultKit's
    /// resumable JSON import can compare the rows of already-present
    /// lineages with the seed (B-1).
    pub fn drawers_carrying_lineages(
        &self,
        lineage_ids: &[uuid::Uuid],
    ) -> Result<Vec<crate::drawer::Drawer>, LocusKitError> {
        self.store.drawers_carrying_lineages(lineage_ids)
    }

    /// Return all drawer ids sharing the same lineage as `row_id`.
    ///
    /// GLK's erase verb reads it before the expunge, to snapshot each
    /// member's content for the wing-lexicon fold. The set the expunge
    /// actually scrubbed is `ExpungeOutcome::scrubbed_ids`, never a second
    /// read of this chain.
    pub fn lineage_chain(&self, row_id: &str) -> Result<Vec<String>, LocusKitError> {
        self.store.lineage_chain(row_id)
    }
}
