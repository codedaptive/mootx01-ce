use crate::drawer::Drawer;
use crate::error::LocusKitError;
use crate::estate::Estate;

impl Estate {
    // -----------------------------------------------------------------------
    // Unfiltered full-corpus reads (recall surface)
    // -----------------------------------------------------------------------

    /// All non-tombstoned proposals in the estate, ordered by `filed_at`
    /// ascending. Estate-level pass-through over `DrawerStore::all_proposals`.
    pub fn all_proposals(&self) -> Result<Vec<crate::proposal::Proposal>, LocusKitError> {
        self.store.all_proposals()
    }

    /// All non-tombstoned associations in the estate, ordered by `filed_at`
    /// ascending. Estate-level pass-through over `DrawerStore::all_associations`.
    pub fn all_associations(&self) -> Result<Vec<crate::association::Association>, LocusKitError> {
        self.store.all_associations()
    }

    /// All non-tombstoned learned references in the estate, ordered by
    /// `filed_at` ascending. Estate-level pass-through over
    /// `DrawerStore::all_learned_references`.
    pub fn all_learned_references(
        &self,
    ) -> Result<Vec<crate::learned_reference::LearnedReference>, LocusKitError> {
        self.store.all_learned_references()
    }

    /// All drawers in the estate, including tombstoned rows. Estate-level
    /// pass-through over `DrawerStore::all_drawers`. Used by GLK to expose
    /// the full-corpus snapshot the dreaming and maintenance readers need
    /// without NeuronKit calling the store directly (B-1 compliance).
    pub fn all_drawers(&self) -> Result<Vec<Drawer>, LocusKitError> {
        self.store.all_drawers()
    }
}
