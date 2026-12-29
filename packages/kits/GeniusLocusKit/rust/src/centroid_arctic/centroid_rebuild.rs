// centroid_arctic/centroid_rebuild.rs — full and scoped container-centroid rebuilds, the rebuild progress
// observer, and the scope's node set.

use std::collections::HashSet;

use uuid::Uuid;

use crate::signal_read::{signal_underlying, SignalReadError, SignalScope};
use crate::{EstateCoordinator, EstateHandle};
use super::ContainerBuildReport;

impl EstateCoordinator {
    /// `rebuild_all_container_centroid_lanes` with the clock in seconds; a stale handle fails the
    /// same way.
    pub fn rebuild_container_centroids(&self, handle: &EstateHandle,
        now_unix_secs: i64, max_sources: usize) -> Result<ContainerBuildReport, SignalReadError> {
        self.rebuild_all_container_centroid_lanes(handle, now_unix_secs * 1000, max_sources)
    }

    /// Register (or clear, with `None`) the host's container-centroid rebuild observer for
    /// `handle`: a full rebuild over a large estate runs for minutes inside one duty batch, and
    /// reports sources folded through this. The drain command and the resident register a stderr
    /// heartbeat; the kit itself never prints.
    pub fn set_centroid_rebuild_progress_observer(&self, handle: &EstateHandle, observer: Option<crate::coordinator::CentroidRebuildProgressObserver>) {
        let mut observers = self.centroid_rebuild_progress_observers.borrow_mut();
        match observer {
            Some(observer) => { observers.insert(*handle, observer); }
            None => { observers.remove(handle); }
        }
    }
    /// Rebuild every container-centroid lane from the estate's active drawers. The drawers are
    /// read once, a page at a time in id order, and folded as read; a rebuild that would pass
    /// `max_sources` fails at that page (member rows it already wrote name an incarnation no lane
    /// row holds, so they are inert). The host's `CentroidRebuildProgressObserver` hears every
    /// 10,000 sources. A stale handle (closed or never opened) fails with `Underlying` carrying
    /// `EstateNotOpen`'s text before checkpoints are deferred or any queue is mounted.
    pub fn rebuild_all_container_centroid_lanes(&self, handle: &EstateHandle, now_millis: i64, max_sources: usize) -> Result<ContainerBuildReport, SignalReadError> {
        self.estate_for(handle).map_err(signal_underlying)?;
        // A rebuild rewrites a member row per (source, ancestor, lane): millions of rows on a large
        // estate, so its checkpoints are deferred like a duty batch's (a no-op nesting when the
        // drain already deferred them).
        let (storage, queue, wal_pages) = self.duty_checkpoint_targets(handle);
        crate::brain::duty_queue::with_deferred_duty_checkpoints(storage.as_deref(), queue.as_ref(), wal_pages,
            || {
                let resources = self.centroid_resources(handle)?;
                let result = resources.update_lane_centroids(handle, &[], false, true, false, now_millis, None, Some(max_sources));
                if result.is_err() { let _ = resources.mark_container_centroids_dirty(handle, now_millis); }
                result
            })
    }
    pub(super) fn centroid_scope_nodes(&self, handle: &EstateHandle, scope: &SignalScope)
        -> Result<Option<HashSet<String>>, SignalReadError> {
        let (id, depth) = match scope {
            SignalScope::Estate => return Ok(None), SignalScope::Wing(id) => (id, 1), SignalScope::Room(id) => (id, 2),
        };
        let estate = self.estate_for(handle).map_err(signal_underlying)?;
        let nodes = estate.node_store().ok_or_else(|| signal_underlying("no node store"))?;
        let root = Uuid::parse_str(id).map_err(signal_underlying)?;
        let node = nodes.get_node(root).map_err(signal_underlying)?.ok_or_else(|| signal_underlying("missing scope node"))?;
        if node.depth != depth || node.lifecycle != 0 { return Err(signal_underlying("invalid centroid scope")); }
        let mut found = HashSet::new(); let mut pending = vec![root];
        while let Some(id) = pending.pop() {
            if !found.insert(id.to_string()) { continue; }
            for child in nodes.child_nodes(id).map_err(signal_underlying)? {
                if child.lifecycle == 0 { pending.push(child.id); }
            }
        }
        Ok(Some(found))
    }

    /// Rebuild only one complete subtree. Other containers and checkpoint rows
    /// retain their publication; no partial ancestor aggregate is published.
    pub fn rebuild_container_centroids_scoped(&self, handle: &EstateHandle, scope: SignalScope,
        now_millis: i64, max_sources: usize) -> Result<ContainerBuildReport, SignalReadError> {
        let Some(nodes) = self.centroid_scope_nodes(handle, &scope)? else {
            return self.rebuild_all_container_centroid_lanes(handle, now_millis, max_sources);
        };
        let estate = self.estate_for(handle).map_err(signal_underlying)?;
        let mut ids = Vec::new(); let mut cursor = None;
        loop {
            let page = estate.active_drawers_after(cursor.as_deref(), 256).map_err(signal_underlying)?;
            if page.is_empty() { break; } cursor = page.last().map(|r| r.id.clone());
            ids.extend(page.into_iter().filter(|r| nodes.contains(&r.parent_node_id.to_lowercase())).map(|r| r.id));
            if ids.len() > max_sources { return Err(signal_underlying("centroid scope source bound exceeded")); }
        }
        let resources = self.centroid_resources(handle)?;
        resources.update_lane_centroids(handle, &ids, false, true, false, now_millis, Some(&nodes), None)
    }
}
