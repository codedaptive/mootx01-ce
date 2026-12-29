use crate::drawer::Drawer;
use crate::error::LocusKitError;
use crate::estate::Estate;

impl Estate {
    /// Up to `limit` drawers in the estate (including tombstoned rows),
    /// in the store's `(eventTime, content, id)` ascending order. Estate-level
    /// pass-through over `DrawerStore::all_drawers_bounded`. The bound is
    /// applied at the storage layer (LIMIT), so the I/O is O(limit), not
    /// O(estate)-then-truncate. `None` reads the full corpus, matching
    /// `all_drawers`. Used by GLK to give the maintenance reader a bounded
    /// scan without NeuronKit reaching the store directly (B-1 compliance).
    pub fn all_drawers_bounded(
        &self,
        limit: Option<usize>,
    ) -> Result<Vec<Drawer>, LocusKitError> {
        self.store.all_drawers_bounded(limit)
    }

    /// Bounded page of active (non-tombstoned) drawers ordered by `id`
    /// ascending, optionally starting strictly after `after_id`.
    /// Estate-level pass-through over `DrawerStore::active_drawers_after`.
    /// Used by GeniusLocusKit's reindex-missing sweep to walk the drawers
    /// table in bounded, cursor-advancing pages instead of reloading the
    /// full table on every pass.
    pub fn active_drawers_after(
        &self,
        after_id: Option<&str>,
        limit: usize,
    ) -> Result<Vec<Drawer>, LocusKitError> {
        self.store.active_drawers_after(after_id, limit)
    }

    /// Active non-dataset IDs in deterministic training order. The production
    /// stores apply the filter, ID-only projection, ordering, and limit before
    /// document bodies are materialized.
    pub fn active_corpus_content_ids_limited(
        &self,
        limit: usize,
    ) -> Result<Vec<String>, LocusKitError> {
        self.store.active_corpus_content_ids_limited(limit)
    }

    /// All non-tombstoned drawers in a room, in the room read's order:
    /// `eventTime`, `content`, then `id` compared case-insensitively.
    ///
    /// Used by `distill_items_sweep` (GeniusLocusKit coordinator) for the
    /// rooms-first sweep: rooms that pass the `operationalAND` skip-gate
    /// are loaded via this call rather than a full `all_drawers` scan.
    /// Delegates to `store.drawers_in_wing_room(wing, room)`.
    pub fn drawers_in_wing_room(
        &self,
        wing: &str,
        room: &str,
    ) -> Result<Vec<crate::drawer::Drawer>, LocusKitError> {
        self.store.drawers_in_wing_room(wing, room)
    }

    /// Every live drawer under `wing` (its rooms and the chests under them)
    /// in one indexed query. Delegates to `store.drawers_in_wing(wing)`. The
    /// wing lexicon cohort (GeniusLocusKit) reads a wing through this rather
    /// than paging the whole estate once per wing.
    pub fn drawers_in_wing(&self, wing: &str) -> Result<Vec<crate::drawer::Drawer>, LocusKitError> {
        self.store.drawers_in_wing(wing)
    }
}
