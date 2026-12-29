use crate::error::LocusKitError;
use crate::estate::Estate;
use crate::node_store::NodeStore;
use persistence_kit::predicate::StoragePredicate;
use persistence_kit::types::{Column, TypedValue};
use std::sync::Arc;
use substrate_lib::merkle_hash;
use substrate_types::content_hash::ContentHash;
use substrate_types::merkle_root::MerkleRoot;
use uuid::Uuid;

use super::deterministic_uuid;

impl Estate {
    /// The leaf hashes of the live, non-withdrawn drawers filed directly
    /// under one container node (a room or a chest).
    ///
    /// Excludes both tombstoned and withdrawn drawers from the snapshot.
    /// Tombstoned drawers have tombstonedAt IS NOT NULL. Withdrawn drawers
    /// have tombstonedAt IS NULL but carry state raw value 18 in bits 0-5
    /// of adjectiveBitmap (mask 0x3F). Including withdrawn drawers in the
    /// snapshot would allow retrieval of content that the user retracted,
    /// violating snapshot completeness.
    fn container_leaf_hashes(
        &self,
        container_node_id: Uuid,
    ) -> Result<Vec<([u8; 16], ContentHash)>, LocusKitError> {
        let rows = self
            .store
            .storage().ok_or_else(|| LocusKitError::DatabaseUnavailable("no storage".to_string()))?
            .row_store()
            .query(
                "drawers",
                Some(&StoragePredicate::And(vec![
                    crate::id_binding::id_eq(Column::new("drawers", "parent_node_id"), &container_node_id),
                    // Exclude tombstoned drawers (irreversible deletion).
                    StoragePredicate::IsNull(Column::new("drawers", "tombstonedAt")),
                    // Exclude withdrawn drawers (state 18, bits 0-5 of adjectiveBitmap).
                    // Withdrawn means the user retracted the drawer; it must not
                    // appear in the live snapshot that commits hash to.
                    StoragePredicate::Not(Box::new(StoragePredicate::BitwiseEq {
                        column: Column::new("drawers", "adjectiveBitmap"),
                        expected: 18,
                        mask: 0x3F,
                    })),
                ])),
                &[],
                None,
                None,
            )
            .map_err(LocusKitError::Storage)?;

        let mut child_hashes: Vec<([u8; 16], ContentHash)> = Vec::new();

        for row in &rows {
            let drawer_id_str = match row.get("id") {
                Some(TypedValue::Text(s)) => s.clone(),
                Some(TypedValue::Uuid(u)) => u.to_string(),
                _ => continue,
            };
            let drawer_uuid = deterministic_uuid(&drawer_id_str);

            let content_hash = match row.get("content_hash") {
                Some(TypedValue::Blob(data)) if data.len() == 32 => {
                    let mut bytes = [0u8; 32];
                    bytes.copy_from_slice(data);
                    ContentHash::new(bytes)
                }
                _ => {
                    // No stored hash — compute on-demand from drawer content.
                    let content = match row.get("content") {
                        Some(TypedValue::Text(s)) => s.as_bytes().to_vec(),
                        _ => Vec::new(),
                    };
                    merkle_hash::leaf(&uuid_to_be_bytes(drawer_uuid), &content, &[])
                }
            };

            child_hashes.push((uuid_to_be_bytes(drawer_uuid), content_hash));
        }

        Ok(child_hashes)
    }

    /// ADR-027 D1: one chest's root, the interior hash over its live drawers.
    pub(crate) fn compute_chest_merkle_root(
        &self,
        chest_node_id: Uuid,
    ) -> Result<MerkleRoot, LocusKitError> {
        Ok(merkle_hash::interior(&self.container_leaf_hashes(chest_node_id)?))
    }

    /// The room root. A room with no chests hashes its direct drawers alone, so an
    /// estate with no chests keeps the same room roots. A room with chests folds its
    /// chests' STORED roots (id order, the same fold the wing applies over rooms) plus,
    /// when drawers sit on the room directly, one entry under the room's own id for their
    /// interior hash. Only the touched chest is rehashed by a rollup; the others are
    /// read back.
    pub(crate) fn compute_room_merkle_root(
        &self,
        room_node_id: Uuid,
    ) -> Result<MerkleRoot, LocusKitError> {
        let direct = self.container_leaf_hashes(room_node_id)?;
        let chests = self.node_store_ref()?.active_chests(room_node_id)?;
        if chests.is_empty() {
            return Ok(merkle_hash::interior(&direct));
        }
        let mut child_roots: Vec<([u8; 16], MerkleRoot)> = chests
            .iter()
            .map(|chest| (uuid_to_be_bytes(chest.id), chest.merkle_root.unwrap_or(MerkleRoot::EMPTY)))
            .collect();
        if !direct.is_empty() {
            child_roots.push((uuid_to_be_bytes(room_node_id), merkle_hash::interior(&direct)));
        }
        Ok(merkle_hash::interior_roots(&child_roots))
    }

    /// Compute the Merkle root for a wing or estate by hashing child
    /// nodes' merkle_roots.
    ///
    /// Uses the typed `interior_roots` overload (NT-Q1) so child
    /// MerkleRoots flow through without type punning.
    pub(super) fn compute_estate_or_wing_merkle_root(
        &self,
        node_store: Arc<NodeStore>,
        parent_node_id: Uuid,
    ) -> Result<MerkleRoot, LocusKitError> {
        let children = node_store.child_nodes(parent_node_id)?;
        let mut child_roots: Vec<([u8; 16], MerkleRoot)> = Vec::new();

        for child in &children {
            let root = child.merkle_root.unwrap_or(MerkleRoot::EMPTY);
            child_roots.push((uuid_to_be_bytes(child.id), root));
        }

        Ok(merkle_hash::interior_roots(&child_roots))
    }
}

/// Convert a UUID to 16-byte big-endian representation.
fn uuid_to_be_bytes(uuid: Uuid) -> [u8; 16] {
    *uuid.as_bytes()
}
