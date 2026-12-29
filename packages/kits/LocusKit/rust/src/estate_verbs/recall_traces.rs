use crate::error::LocusKitError;
use crate::estate::Estate;
use super::canonical_recall_time::canonical_recall_time;

impl Estate {
    /// Delete recall-trace rows whose `recalled_at` is strictly before
    /// `cutoff`. Estate-level pass-through over
    /// `DrawerStore::prune_recall_traces`. Returns the number of rows deleted.
    ///
    /// Called by the dreaming daemon's reward sweep to keep the recall_trace
    /// table bounded. `cutoff` is an RFC 3339 string derived from the
    /// caller's deterministic `now`, compared in the millisecond form
    /// ([`canonical_recall_time`]).
    pub fn prune_recall_traces(&self, cutoff: &str) -> Result<usize, LocusKitError> {
        self.store.prune_recall_traces(&canonical_recall_time(cutoff, "cutoff")?)
    }

    /// Bulk-mark recall-trace rows for `target` in the window `[since, now]`.
    ///
    /// Over `DrawerStore::mark_recall_traces_used`. Both `since` and `now`
    /// are RFC 3339 strings, compared in the millisecond form
    /// ([`canonical_recall_time`]). Returns the number of rows whose `used`
    /// bit was flipped.
    pub fn mark_recall_traces_used(
        &self,
        target: &str,
        since: &str,
        now: &str,
    ) -> Result<usize, LocusKitError> {
        self.store.mark_recall_traces_used(
            target,
            &canonical_recall_time(since, "since")?,
            &canonical_recall_time(now, "now")?,
        )
    }

    /// Count all rows in the recall_trace table.
    ///
    /// Estate-level pass-through over `DrawerStore::count_recall_traces`.
    /// Used by estate-status reporting.
    pub fn count_recall_traces(&self) -> Result<usize, LocusKitError> {
        self.store.count_recall_traces()
    }

    /// Recall-trace rows whose `recalled_at` falls in `[since, now]` (both
    /// bounds inclusive). Both parameters are RFC 3339 strings, compared in
    /// the millisecond form ([`canonical_recall_time`]). Over
    /// `DrawerStore::recent_recall_traces`. Used by GLK to surface the
    /// dreaming daemon's reward window (B-1 compliance).
    pub fn recent_recall_traces(
        &self,
        since: &str,
        now: &str,
    ) -> Result<Vec<crate::recall_trace_item::RecallTraceItem>, LocusKitError> {
        self.store.recent_recall_traces(
            &canonical_recall_time(since, "since")?,
            &canonical_recall_time(now, "now")?,
        )
    }

    /// The recall-trace row with `id`, or `None` when no row has that id.
    /// Over `DrawerStore::get_recall_trace`.
    pub fn get_recall_trace(
        &self,
        id: &str,
    ) -> Result<Option<crate::recall_trace_item::RecallTraceItem>, LocusKitError> {
        self.store.get_recall_trace(id)
    }

    /// Insert recall-trace rows directly: the GLK recall path's trace write
    /// and maintenance/test seeding for the D3 quiet clock. Each `recalled_at`
    /// is stored in the millisecond form ([`canonical_recall_time`]). `now`
    /// is the caller's instant (epoch milliseconds), passed to the store's
    /// source transaction.
    pub fn insert_recall_traces_at(
        &self,
        items: &[crate::recall_trace_item::RecallTraceItem],
        now: i64,
    ) -> Result<(), LocusKitError> {
        let canonical = items
            .iter()
            .map(|item| {
                let mut item = item.clone();
                item.recalled_at = canonical_recall_time(&item.recalled_at, "recalled_at")?;
                Ok(item)
            })
            .collect::<Result<Vec<_>, LocusKitError>>()?;
        self.store.insert_recall_traces(&canonical, now)
    }

    /// Write one `recall_ratings` row per rating (insert or replace on
    /// `drawer_id`). Delegates to `DrawerStore::upsert_recall_ratings`.
    pub fn upsert_recall_ratings(
        &self,
        ratings: &[crate::recall_rating::RecallRating],
    ) -> Result<(), LocusKitError> {
        self.store.upsert_recall_ratings(ratings)
    }

    /// Ratings for `ids`; ids without a `recall_ratings` row are absent.
    /// Delegates to `DrawerStore::recall_ratings`.
    pub fn recall_ratings(
        &self,
        ids: &[&str],
    ) -> Result<Vec<crate::recall_rating::RecallRating>, LocusKitError> {
        self.store.recall_ratings(ids)
    }

    /// Constituent IDs behind a vague item's active `_consolidated_from`
    /// tunnels (§ 4.4, hop 2). Delegates to
    /// `DrawerStore::constituent_ids_for_vague_item`.
    pub fn constituent_ids_for_vague_item(
        &self,
        vague_drawer_id: &str,
    ) -> Result<Vec<String>, LocusKitError> {
        self.store.constituent_ids_for_vague_item(vague_drawer_id)
    }
}
