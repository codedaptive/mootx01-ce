//! `DrawerStoreCore::file_conflict_proposal_in_transaction`: one function of 166 lines; stays whole under the small-files conversion's no-logic-change rule.
use super::*;

impl DrawerStoreCore {
    /// Revalidate and file one request against the batch transaction snapshot.
    pub(super) fn file_conflict_proposal_in_transaction(
        &self,
        txn: &dyn persistence_kit::storage::StorageTransaction,
        request: &crate::drawer_store::AtomicConflictProposalRequest,
        now: i64,
    ) -> Result<crate::drawer_store::AtomicConflictProposalOutcome, LocusKitError> {
        use crate::drawer_store::{conflict_proposal_digests, AtomicConflictProposalOutcome};

        validate_non_empty(&request.renewal_identity, "renewal_identity")?;
        validate_non_empty(&request.replay_identity, "replay_identity")?;
        let row_store = txn.row_store();
        let source_rows = row_store.query(
            T_DRAWERS,
            Some(&text_id_eq(Column::new(T_DRAWERS, "id"), &request.source_drawer_id)),
            &[], None, None,
        ).map_err(LocusKitError::Storage)?;
        let target_rows = row_store.query(
            T_DRAWERS,
            Some(&text_id_eq(Column::new(T_DRAWERS, "id"), &request.target_drawer_id)),
            &[], None, None,
        ).map_err(LocusKitError::Storage)?;
        // Malformed identities and unsupported instants are errors, not stale
        // evidence. Fresh-row validation must finish before any replay can answer.
        let (Some(source_row), Some(target_row)) = (preferred_row(&source_rows, "id", &request.source_drawer_id), preferred_row(&target_rows, "id", &request.target_drawer_id)) else {
            return Ok(AtomicConflictProposalOutcome::Stale);
        };
        let source = drawer_from_row(source_row)?;
        let target = drawer_from_row(target_row)?;
        for timestamp in [source.event_time, source.filed_at, target.event_time, target.filed_at]
            .into_iter().chain(source.tombstoned_at).chain(target.tombstoned_at)
        {
            validate_conflict_proposal_timestamp(timestamp)?;
        }
        if source.tombstoned_at.is_some() || target.tombstoned_at.is_some() {
            return Ok(AtomicConflictProposalOutcome::Stale);
        }
        if request.pair_key != conflict_proposal_pair_key(&source.id, &target.id) {
            return Ok(AtomicConflictProposalOutcome::Stale);
        }
        let (source_digest, evidence_digest) = conflict_proposal_digests(&source, &target, request.tier, &request.renewal_identity);
        if source_digest != request.source_digest || evidence_digest != request.evidence_digest {
            return Ok(AtomicConflictProposalOutcome::Stale);
        }
        // Atomic filing is an authority boundary, so inspect the raw
        // bitmap fields here rather than using the retrieval-facing
        // fallbacks. Reserved state raws must not become Active, and
        // reserved sensitivity raws must not become Normal.
        let source_state_raw = bit_field::extract_field(source.adjective_bitmap, 0, 6);
        let target_state_raw = bit_field::extract_field(target.adjective_bitmap, 0, 6);
        let source_sensitivity_raw = bit_field::extract_field(source.adjective_bitmap, 6, 6);
        let target_sensitivity_raw = bit_field::extract_field(target.adjective_bitmap, 6, 6);
        let is_recognized_sensitivity_raw = |raw| matches!(raw, 0 | 16 | 32 | 48);
        if !declared_state_raws::is_currently_believed(source_state_raw)
            || !declared_state_raws::is_currently_believed(target_state_raw)
            || !is_recognized_sensitivity_raw(source_sensitivity_raw)
            || !is_recognized_sensitivity_raw(target_sensitivity_raw)
        {
            return Ok(AtomicConflictProposalOutcome::Stale);
        }
        // Endpoint placement is part of the write authority: resolve
        // both active room/wing paths from the same serializable
        // snapshot as the evidence, pair history, and insertion.
        // Caller-supplied coordinates would create a TOCTOU seam.
        // `Ok(None)` is a drawer without an active endpoint (the
        // filing is stale); `Err` is a storage fault.
        let endpoint = |drawer: &Drawer| -> Result<Option<(String, String)>, LocusKitError> {
            let node_is_active_at_depth = |node: &StorageRow, expected_depth: i64| {
                matches!(node.get("depth"), Some(TypedValue::Int(depth)) if *depth == expected_depth)
                    && matches!(node.get("lifecycle"), Some(TypedValue::Int(0)))
                    && matches!(node.get("tombstoned_hlc"), None | Some(TypedValue::Null))
                    && matches!(node.get("tombstoned_at"), None | Some(TypedValue::Null))
            };
            let node_value_is_null = |value: Option<&TypedValue>| {
                matches!(value, None | Some(TypedValue::Null))
            };
            if Uuid::parse_str(&drawer.parent_node_id).is_err() {
                return Ok(None);
            }
            let parent_rows = row_store.query(
                T_NODES,
                Some(&text_id_eq(Column::new(T_NODES, "id"), &drawer.parent_node_id)),
                &[], Some(1), None,
            ).map_err(LocusKitError::Storage)?;
            let Some(parent) = parent_rows.first() else { return Ok(None) };
            // The parent is the room, or an active chest under it
            // (LOCUSKIT_SPEC § 12); the endpoint is always the room.
            let chest_depth = i64::from(crate::node_store::NodeStore::CHEST_DEPTH);
            let room_rows;
            let room: &StorageRow = if node_is_active_at_depth(parent, chest_depth) {
                let room_id = string_value_of(parent.get("parent_id"));
                if Uuid::parse_str(&room_id).is_err() {
                    return Ok(None);
                }
                room_rows = row_store.query(
                    T_NODES,
                    Some(&text_id_eq(Column::new(T_NODES, "id"), &room_id)),
                    &[], Some(1), None,
                ).map_err(LocusKitError::Storage)?;
                let Some(r) = room_rows.first() else { return Ok(None) };
                r
            } else {
                parent
            };
            if !node_is_active_at_depth(room, 2) {
                return Ok(None);
            }
            let room_name = string_value_of(room.get("display_name"));
            let wing_id = string_value_of(room.get("parent_id"));
            if room_name.is_empty() || Uuid::parse_str(&wing_id).is_err() {
                return Ok(None);
            }
            let wing_rows = row_store.query(
                T_NODES,
                Some(&text_id_eq(Column::new(T_NODES, "id"), &wing_id)),
                &[], Some(1), None,
            ).map_err(LocusKitError::Storage)?;
            let Some(wing) = wing_rows.first() else { return Ok(None) };
            let wing_name = string_value_of(wing.get("display_name"));
            let root_id = string_value_of(wing.get("parent_id"));
            if !node_is_active_at_depth(wing, 1)
                || wing_name.is_empty()
                || Uuid::parse_str(&root_id).is_err()
            {
                return Ok(None);
            }
            let root_rows = row_store.query(
                T_NODES,
                Some(&text_id_eq(Column::new(T_NODES, "id"), &root_id)),
                &[], Some(1), None,
            ).map_err(LocusKitError::Storage)?;
            let Some(root) = root_rows.first() else { return Ok(None) };
            if !node_is_active_at_depth(root, 0)
                || !node_value_is_null(root.get("parent_id"))
            {
                return Ok(None);
            }
            Ok(Some((wing_name, room_name)))
        };
        let Some((source_wing, source_room)) = endpoint(&source)? else {
            return Ok(AtomicConflictProposalOutcome::Stale);
        };
        let Some((target_wing, target_room)) = endpoint(&target)? else {
            return Ok(AtomicConflictProposalOutcome::Stale);
        };
        if let Some(outcome) = conflict_proposal_history_outcome(&*row_store, request)? {
            return Ok(outcome);
        }
        let mut tunnel = Tunnel::new(
            Uuid::new_v4().to_string(), source_wing, source_room, target_wing, target_room,
            format!("{} [locus-proposal:v1;replay={}]", request.label,
                request.replay_identity.bytes().map(|byte| format!("{byte:02x}")).collect::<String>()),
            "aria-v2-contradiction".to_owned(), now,
        );
        tunnel.source_drawer_id = Some(source.id.clone());
        tunnel.target_drawer_id = Some(target.id.clone());
        tunnel.kind = TunnelKind::Contradicts;
        tunnel.operational_bitmap = substrate_kernel::bit_field::write_field(
            TunnelLifecycle::Proposed.raw_value(),
            substrate_kernel::bit_field::write_field(TunnelOriginClass::Derived.raw_value(), 0, 6, 3), 3, 3,
        );
        // The endpoints' tier is stamped by `stamped_tunnel`, read
        // through this transaction's rows.
        let tunnel = stamped_tunnel(&*row_store, &tunnel)?;
        row_store.insert(T_TUNNELS, tunnel_values(&tunnel)).map_err(LocusKitError::Storage)?;
        Ok(AtomicConflictProposalOutcome::Created { tunnel_id: tunnel.id, lifecycle: "proposed".to_owned() })
    }
}
