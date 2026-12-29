//! The `MemoryListSnapshotProvider` impl for `AriaMemoryListSnapshotProvider`,
//! with the context checks, node decoding and capture-error mapping only it
//! uses.

use std::collections::HashMap;

use locus_kit::inventory_snapshot_decode::{decode_inventory_snapshot, decode_node_row, InventorySnapshotNode};
use persistence_kit::inventory_snapshot::{InventorySnapshotError, InventorySnapshotLimits};
use uuid::Uuid;

use crate::v2::memory_list::{
    MemoryListAuthorization, MemoryListError, MemoryListFilter, MemoryListSnapshot, MemoryListSnapshotProvider,
};

use super::inventory_unavailable::inventory_unavailable;
use super::project_complete_inventory::project_complete_inventory;
use super::{AriaMemoryListSnapshotProvider, MemoryListAuthorizationAuthority, MemoryListAuthorizedContext};

impl<A: MemoryListAuthorizationAuthority> MemoryListSnapshotProvider
    for AriaMemoryListSnapshotProvider<A>
{
    fn authorize(
        &self,
        requested_estate_id: Option<Uuid>,
    ) -> Result<MemoryListAuthorization, MemoryListError> {
        let context = self.authority.authorize_memory_list(requested_estate_id)?;
        validate_context(&context, None)?;
        Ok(context.public_authorization())
    }

    fn capture_authorized_inventory(
        &self,
        authorization: &MemoryListAuthorization,
        wing: &str,
        room: Option<&str>,
        filter: Option<MemoryListFilter>,
    ) -> Result<MemoryListSnapshot, MemoryListError> {
        // Admission is checked before acquiring the storage Arc and before the
        // capture transaction begins.
        let before = self.authority.revalidate_memory_list(authorization)?;
        validate_context(&before, Some(authorization))?;
        let storage = self
            .coordinator
            .lock()
            .map_err(|_| inventory_unavailable())?
            .inventory_snapshot_storage(&before.estate_handle)
            .map_err(|_| inventory_unavailable())?;
        let snapshot = storage
            .capture_inventory_snapshot(InventorySnapshotLimits::production())
            .map_err(map_capture_error)?;

        // A changed authority or generation after capture invalidates the
        // entire result; no row from the captured state may be released.
        let after_capture = self.authority.revalidate_memory_list(authorization)?;
        validate_same_context(&before, &after_capture)?;

        let entries = decode_inventory_snapshot(&snapshot.drawers, &snapshot.nodes)
            .map_err(|_| inventory_unavailable())?;
        let nodes = decode_nodes(&snapshot.nodes)?;
        // The call's start_date / end_date window is fixed
        // at snapshot capture: a resumed page reads the same rows.
        let window = (self.call_event_window)()
            .map_err(|(path, message)| MemoryListError::invalid(path, message))?;
        let rows = project_complete_inventory(entries, &nodes, wing, room, filter, window, self.event_time_iso)?;

        // Keep the revalidation closest to release as well as around capture.
        let before_return = self.authority.revalidate_memory_list(authorization)?;
        validate_same_context(&before, &before_return)?;
        Ok(MemoryListSnapshot {
            estate_id: before.estate_id,
            authorization_generation: before.authorization_generation,
            drawer_rows: snapshot.drawers.len(),
            node_rows: snapshot.nodes.len(),
            serialized_row_bytes: snapshot.serialized_row_bytes(),
            rows,
        })
    }

    fn revalidate(&self, authorization: &MemoryListAuthorization) -> Result<(), MemoryListError> {
        let context = self.authority.revalidate_memory_list(authorization)?;
        validate_context(&context, Some(authorization))
    }
}

fn decode_nodes(
    rows: &[persistence_kit::types::StorageRow],
) -> Result<HashMap<Uuid, InventorySnapshotNode>, MemoryListError> {
    rows.iter()
        .map(|row| decode_node_row(row).map(|node| (node.id, node)))
        .collect::<Result<HashMap<_, _>, _>>()
        .map_err(|_| inventory_unavailable())
}

fn validate_context(
    context: &MemoryListAuthorizedContext,
    expected: Option<&MemoryListAuthorization>,
) -> Result<(), MemoryListError> {
    if context.estate_id != Uuid::from_bytes(context.estate_handle.estate_uuid)
        || context.authorization_generation.is_empty()
        || context.caller_binding.is_empty()
        || context.context_id.is_empty()
        || context.policy_version.is_empty()
    {
        return Err(inventory_unavailable());
    }
    if let Some(expected) = expected {
        if context.public_authorization() != *expected {
            return Err(inventory_unavailable());
        }
    }
    Ok(())
}

fn validate_same_context(
    expected: &MemoryListAuthorizedContext,
    actual: &MemoryListAuthorizedContext,
) -> Result<(), MemoryListError> {
    validate_context(actual, Some(&expected.public_authorization()))?;
    if actual.estate_id != expected.estate_id
        || actual.estate_handle != expected.estate_handle
        || actual.authorization_generation != expected.authorization_generation
    {
        return Err(inventory_unavailable());
    }
    Ok(())
}

fn map_capture_error(error: InventorySnapshotError) -> MemoryListError {
    match error {
        InventorySnapshotError::RowLimitExceeded { .. }
        | InventorySnapshotError::ByteLimitExceeded { .. }
        | InventorySnapshotError::LimitExceedsProduction { .. } => {
            MemoryListError::inventory_too_large(
                "The complete authorized memory inventory exceeds the snapshot limit.",
            )
        }
        InventorySnapshotError::Storage(_) => inventory_unavailable(),
    }
}
