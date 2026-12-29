//! `Estate::rebin_room`: the room re-bin that deals a room's live drawers
//! into chests by content key (ADR-026, spec § 12).

use crate::error::LocusKitError;
use crate::estate::Estate;
use crate::estate_verbs::{is_hidden_adjective, CHEST_REBIN_VERB};
use engram_lib::chest_placement;
use engram_lib::morton_key::MortonKey;
use std::collections::{BTreeMap, HashSet};
use substrate_ml::content_fingerprint;
use uuid::Uuid;

impl Estate {
    /// Re-bin a room: every live drawer in the room's subtree is keyed by
    /// its content (ADR-026 D2), sorted, and dealt into ⌈n / fill⌉ chests
    /// named by their low keys; the drawer moves land in one transaction
    /// with one audit event, and chests the deal did not produce are
    /// tombstoned. Idempotent: a second re-bin of an unchanged room moves
    /// nothing and names the same chests with the same derived ids, which
    /// is what lets two synced devices converge (D7). Returns the chest
    /// count. A room with no live drawers ends with no chests. `now` is
    /// epoch milliseconds, the store's clock unit.
    ///
    /// Every stamp is drawn before any write (chest `created_hlc` from the
    /// node store's generator, the audit event's from the estate clock, I-28),
    /// so either clock exhausted (`HlcCounterExhausted`) refuses with nothing
    /// written. Chests are created before the move transaction, so a failed
    /// one can leave an empty chest; the next re-bin reuses or tombstones it,
    /// and an empty chest changes no read.
    pub fn rebin_room(&self, wing: &str, room: &str, now: i64) -> Result<usize, LocusKitError> {
        let room_node = self.existing_room_node(wing, room)?.ok_or_else(|| {
            LocusKitError::InvalidContent(format!("rebin_room: room {wing}/{room} does not exist"))
        })?;
        let ns = self.node_store.as_ref().expect("existing_room_node found a room, so the node store exists");
        let storage = self.store.storage().ok_or_else(|| {
            LocusKitError::DatabaseUnavailable("rebin_room: no storage".to_string())
        })?;
        let drawers = self.store.drawers_in_wing_room(wing, room)?;
        let mut assignments: Vec<(Uuid, String, Vec<String>)> = Vec::new();
        let mut kept: HashSet<Uuid> = HashSet::new();
        // Two deals: the visible drawers and the hidden (restricted or
        // secret) ones, each into chests of its own class, so a hidden
        // drawer never decides which chest a visible drawer lands in
        // (`NodeStore::chest_name`).
        for hidden in [false, true] {
            let mut keyed: Vec<(MortonKey, String, String)> = drawers
                .iter()
                .filter(|d| is_hidden_adjective(d.adjective_sensitivity()) == hidden)
                .map(|d| (chest_placement::key(&content_fingerprint::fingerprint(&d.content)), d.id.clone(), d.parent_node_id.clone()))
                .collect();
            if keyed.is_empty() {
                continue;
            }
            // Ties on the key break on the id so the deal is deterministic.
            keyed.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
            let keys: Vec<MortonKey> = keyed.iter().map(|k| k.0).collect();
            let ranges = chest_placement::deal(&keys, chest_placement::FILL);
            // Identical content gives identical keys; a second range at the
            // same low key is its own chest, named by ordinal.
            let mut ordinals: BTreeMap<String, usize> = BTreeMap::new();
            let mut start = 0usize;
            for range in &ranges {
                let hex = range.low.hex();
                let ordinal = *ordinals.get(&hex).unwrap_or(&0);
                ordinals.insert(hex.clone(), ordinal + 1);
                let name = crate::node_store::NodeStore::chest_name(&hex, hidden, ordinal);
                let chest_id = crate::node_store::NodeStore::chest_id(room_node.id, &name);
                kept.insert(chest_id);
                let chest_text = chest_id.to_string();
                let moving: Vec<String> = keyed[start..start + range.count]
                    .iter()
                    .filter(|k| k.2 != chest_text)
                    .map(|k| k.1.clone())
                    .collect();
                assignments.push((chest_id, name, moving));
                start += range.count;
            }
        }
        let chest_count = assignments.len();

        // Before the first write: one node-store stamp per chest, then the
        // event's from the estate clock (I-28); either exhausted writes nothing.
        let chest_stamps = assignments.iter().map(|_| ns.generate_hlc(now)).collect::<Result<Vec<_>, _>>()?;
        let stamp = self.store.draw_audit_stamp(now)?;
        for ((_, name, _), created_hlc) in assignments.iter().zip(chest_stamps) {
            ns.create_chest_stamped(room_node.id, name, now, created_hlc)?;
        }

        let changed_by = self.store.read_manifest().map(|m| m.owner_identifier).unwrap_or_default();
        let actor = if changed_by.is_empty() { "estate".to_string() } else { changed_by };
        let zero = (0i64, 0i64, 0i64);
        let anchor = substrate_lib::verbs::LatticeAnchor::udc("000");
        let row_id = substrate_lib::verbs::RowId(room_node.id.as_u128());
        let estate_uuid = self.estate_uuid().as_u128();
        let event = substrate_lib::verbs::AuditEvent {
            event_id: substrate_lib::audit_gate::content_id(estate_uuid, row_id, &stamp, CHEST_REBIN_VERB, zero, anchor),
            estate_uuid,
            row_id,
            hlc: stamp,
            verb: CHEST_REBIN_VERB.to_string(),
            before_bitmaps: Some(zero),
            after_bitmaps: zero,
            before_lattice_anchor: Some(anchor),
            after_lattice_anchor: anchor,
            actor,
            reason: Some(format!("room={wing}/{room} drawers={} chests={}", drawers.len(), chest_count)),
        };
        let audit_row = crate::drawer_store_inmemory::pk_audit_event_from(&event);
        storage
            .transaction(persistence_kit::storage::IsolationLevel::Serializable, &mut |txn| {
                for (chest_id, _, drawer_ids) in &assignments {
                    if drawer_ids.is_empty() {
                        continue;
                    }
                    let mut values = BTreeMap::new();
                    values.insert(
                        "parent_node_id".to_string(),
                        persistence_kit::types::TypedValue::Text(chest_id.to_string()),
                    );
                    txn.row_store().update(
                        "drawers",
                        values,
                        &persistence_kit::predicate::StoragePredicate::In( // id-binding: stored-row key
                            persistence_kit::types::Column::new("drawers", "id"),
                            drawer_ids.iter().map(|id| persistence_kit::types::TypedValue::Text(id.clone())).collect(),
                        ),
                    )?;
                }
                txn.audit_log().append(audit_row.clone())
            })
            .map_err(LocusKitError::Storage)?;
        for chest in ns.active_chests(room_node.id)? {
            if !kept.contains(&chest.id) {
                ns.tombstone_node(chest.id, now)?;
            }
        }
        // ADR-027 D1: every chest carries its own root and the room folds
        // them. The deal moved drawers between chests, so each kept chest's
        // stored root is recomputed here and the room, wing and estate roots
        // rolled up over them; an incremental rollup after a later write
        // then folds current sibling roots, never empty or stale ones.
        for chest_id in &kept {
            let root = self.compute_chest_merkle_root(*chest_id)?;
            ns.update_merkle_root(*chest_id, &root, now)?;
        }
        self.rollup_merkle_roots(room_node.id, now)?;
        Ok(chest_count)
    }
}
