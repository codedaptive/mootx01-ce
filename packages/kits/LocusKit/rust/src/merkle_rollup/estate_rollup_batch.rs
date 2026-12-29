use crate::error::LocusKitError;
use crate::estate::Estate;
use std::collections::HashMap;
use uuid::Uuid;

impl Estate {
    /// Roll up the Merkle roots of the rooms the given drawers live in — each
    /// room exactly ONCE (coalesced), using the room's drawers' latest
    /// `filed_at` as the deterministic `now`.
    ///
    /// This is the deferred, off-the-capture-path rollup. Capture does not roll
    /// up inline: a per-write rollup is O(room), so a bulk import would be O(N²)
    /// and peg the CPU. Instead the rollup rides the estate's single QueueKit work
    /// queue — the encode drain worker hands this method the drawer ids it just
    /// drained, and the touched rooms roll up here, off the write path and
    /// coalesced. Ids that don't resolve to a live drawer are skipped (e.g. the
    /// queue's wake marker). Deterministic: the `now` for each room is sourced
    /// from its own drawers' `filed_at`, never a wall clock.
    pub fn rollup_rooms_for_drawers(&self, drawer_ids: &[String]) -> Result<(), LocusKitError> {
        let containers = self.rollup_containers_for_drawers(drawer_ids)?;
        self.rollup_containers(&containers)
    }

    /// The containers `drawer_ids` live in, each with the latest `filed_at` among those drawers:
    /// the first half of `rollup_rooms_for_drawers`. A caller that coalesces several batches into
    /// one rollup (the encode drain's rider) gathers these and passes them to `rollup_containers`.
    /// Ids that don't resolve to a drawer are skipped.
    pub fn rollup_containers_for_drawers(&self, drawer_ids: &[String]) -> Result<HashMap<Uuid, i64>, LocusKitError> {
        // container node id → latest filed_at among this batch's drawers in
        // it. The container is the drawer's parent: its chest, or the room
        // when the room holds it directly (ADR-027 D1).
        let mut containers: HashMap<Uuid, i64> = HashMap::new();
        // One batched by-id read (the store queries it in chunks under SQLite's variable limit):
        // an import's rollup passes every drawer it wrote.
        let refs: Vec<&str> = drawer_ids.iter().map(String::as_str).collect();
        for drawer in self.store.get_drawers(&refs)? {
            let Ok(container) = Uuid::parse_str(&drawer.parent_node_id) else { continue };
            let entry = containers.entry(container).or_insert(drawer.filed_at);
            if drawer.filed_at > *entry {
                *entry = drawer.filed_at;
            }
        }
        Ok(containers)
    }

    /// Roll up `containers` (container node id → the `now` its rollup stamps): each container's
    /// chest and room, then every touched wing once, then the estate root once. The second half of
    /// `rollup_rooms_for_drawers`; the roots equal a full recompute's.
    pub fn rollup_containers(&self, containers: &HashMap<Uuid, i64>) -> Result<(), LocusKitError> {
        // Each level once per batch: every touched room, then every touched
        // wing, then the estate root. Rolling the whole chain per container
        // rehashes the estate root, a read of every wing node, once per
        // container. On a wing-per-item estate that is one estate-root hash per
        // container in the batch.
        // Deterministic: a wing's `now` is the latest of its rooms' in this
        // batch, the estate's the latest of the wings'.
        let mut wings: HashMap<Uuid, i64> = HashMap::new();
        for (&container, &now) in containers {
            if let Some(wing_node_id) = self.rollup_room_subtree(container, now)? {
                let entry = wings.entry(wing_node_id).or_insert(now);
                if now > *entry {
                    *entry = now;
                }
            }
        }
        let mut estate_now: Option<i64> = None;
        for (wing, now) in wings {
            self.rollup_wing_root(wing, now)?;
            estate_now = Some(estate_now.map_or(now, |e| e.max(now)));
        }
        if let Some(now) = estate_now {
            self.rollup_estate_root(now)?;
        }
        Ok(())
    }

    /// The whole chain for one container: its chest and room, its wing, the
    /// estate root. The single-write path (`rebin_room`, `withdraw`, `expunge`); a
    /// drained batch goes through `rollup_rooms_for_drawers`, which folds the
    /// wing and estate steps across the batch.
    pub fn rollup_merkle_roots(
        &self,
        container_node_id: Uuid,
        now: i64,
    ) -> Result<(), LocusKitError> {
        let Some(wing_node_id) = self.rollup_room_subtree(container_node_id, now)? else {
            return Ok(());
        };
        self.rollup_wing_root(wing_node_id, now)?;
        self.rollup_estate_root(now)
    }
}
