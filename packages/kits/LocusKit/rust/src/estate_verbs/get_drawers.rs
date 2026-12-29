use crate::error::LocusKitError;
use crate::estate::Estate;
use crate::filter::HydrationLevel;
use std::collections::HashSet;

impl Estate {
    /// Fetch one drawer by id (None when absent). Delegates to
    /// `DrawerStore::get_drawer`.
    pub fn get_drawer(
        &self,
        id: &str,
    ) -> Result<Option<crate::drawer::Drawer>, LocusKitError> {
        self.store.get_drawer(id)
    }

    /// Batch by-id load at a chosen hydration level, with no frame applied:
    /// each id once, in first-occurrence order, absent ids skipped, tombstoned
    /// rows returned unfiltered. At `Structured`/`BitmapOnly` the body is never
    /// read (`content == ""`); at `Full` every column is. Delegates to
    /// `DrawerStore::get_drawers_at`.
    pub fn get_drawers_at(
        &self,
        ids: &[String],
        hydration_level: HydrationLevel,
    ) -> Result<Vec<crate::drawer::Drawer>, LocusKitError> {
        self.store.get_drawers_at(ids, hydration_level)
    }

    /// Batch fetch by ids; absent ids are skipped. One `DrawerStore::get_drawers`
    /// call serves the batch (on the storage-backed store, one indexed `IN`
    /// query per chunk of expanded spellings). The result follows `ids` order,
    /// an id repeated in `ids` repeated in the result, as callers that zip the
    /// result against their ids expect. Each request selects exact, uppercase,
    /// then lowercase through the shared lookup; selected drawers are returned
    /// unchanged.
    ///
    /// The batch result carries only decoded ids, and two physical copies can
    /// decode to one id (a native UUID and its lowercase TEXT copy on
    /// InMemory). A request whose selection lands on such an id cannot tell
    /// the copies apart here, so it is answered by one `DrawerStore::get_drawer`
    /// per distinct caller text, which applies the shared physical preference
    /// inside the store. Requests without such a collision take no extra read.
    pub fn get_drawers(
        &self,
        ids: &[&str],
    ) -> Result<Vec<crate::drawer::Drawer>, LocusKitError> {
        let mut by_id = std::collections::HashMap::new();
        let mut collided = HashSet::new();
        for drawer in self.store.get_drawers(ids)? {
            if let Some(previous) = by_id.insert(drawer.id.clone(), drawer) {
                collided.insert(previous.id);
            }
        }
        let mut point_reads: std::collections::HashMap<&str, Option<crate::drawer::Drawer>> =
            std::collections::HashMap::new();
        let mut out = Vec::with_capacity(ids.len());
        for &id in ids {
            let selected = crate::id_binding::text_id_spellings(id).into_iter()
                .find(|spelling| by_id.contains_key(spelling));
            let drawer = match selected {
                Some(spelling) if collided.contains(&spelling) => match point_reads.entry(id) {
                    std::collections::hash_map::Entry::Occupied(read) => read.get().clone(),
                    std::collections::hash_map::Entry::Vacant(slot) => slot.insert(self.store.get_drawer(id)?).clone(),
                },
                Some(spelling) => by_id.get(&spelling).cloned(),
                None => None,
            };
            out.extend(drawer);
        }
        Ok(out)
    }

    // -----------------------------------------------------------------------
    // Dataset handle verb surface
    // -----------------------------------------------------------------------

    /// Return the drawer for `row_id`, or `None` when no row exists.
    ///
    /// Tombstoned and content-zeroed rows are returned unfiltered so the
    /// caller can inspect state after an expunge. Used by the GLK coordinator's
    /// `expunge` to read the drawer content BEFORE the storage expunge zeroes
    /// the blob, enabling the dataset-erase cascade to extract `dataset_id`
    /// from a `ContentKind::Dataset` handle.
    pub fn drawer_by_id(&self, row_id: &str) -> Result<Option<crate::drawer::Drawer>, LocusKitError> {
        self.store.get_drawer(row_id)
    }
}
