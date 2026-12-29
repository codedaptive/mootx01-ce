//! The complete public rows of a decoded inventory for one wing, room, filter
//! and event window.

use std::collections::HashMap;

use locus_kit::adjectives::AdjectiveExportability;
use locus_kit::provenance::Sensitivity;
use locus_kit::inventory_snapshot_decode::{InventorySnapshotEntry, InventorySnapshotNode};
use uuid::Uuid;

use crate::v2::memory_list::{MemoryListError, MemoryListFilter, MemoryListSnapshotRow};

use super::project_entry::project_entry;

pub(super) fn project_complete_inventory(
    entries: Vec<InventorySnapshotEntry>,
    nodes: &HashMap<Uuid, InventorySnapshotNode>,
    wing: &str,
    room: Option<&str>,
    filter: Option<MemoryListFilter>,
    window: Option<(Option<i64>, Option<i64>)>,
    event_time_iso: fn(i64) -> String,
) -> Result<Vec<MemoryListSnapshotRow>, MemoryListError> {
    Ok(entries
        .into_iter()
        // Capture provenance is immutable and independently sensitivity-tagged.
        // The fail-closed decode reads an undeclared raw as Secret rather than
        // taking the neutral decoder's Normal fallback; only Normal and
        // Elevated are listed.
        .filter(|entry| matches!(
            Sensitivity::from_provenance_fail_closed(entry.drawer.provenance),
            Sensitivity::Normal | Sensitivity::Elevated
        ))
        // A row whose event happened outside the call's window is not listed.
        .filter(|entry| window.map_or(true, |(start, end)| {
            start.map_or(true, |s| entry.drawer.event_time >= s)
                && end.map_or(true, |e| entry.drawer.event_time <= e)
        }))
        // Exportability is adjective bits 12-17, decoded with the same rule the
        // Locus exportability gate uses (an unknown value reads as Private). It
        // is a separate axis from the bulk sensitivity gate applied to every
        // listing: a Normal drawer can be Private, so only this arm keeps it out.
        .filter(|entry| {
            filter != Some(MemoryListFilter::Exportable)
                || AdjectiveExportability::from_raw((entry.drawer.adjective_bitmap >> 12) & 0x3F)
                    == AdjectiveExportability::Public
        })
        .map(|entry| {
            project_entry(
                entry,
                nodes,
                filter == Some(MemoryListFilter::MissingSubject),
                event_time_iso,
            )
        })
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .filter(|row| {
            row.eligibility_state == "current"
                && row.visibility_state == "bulk_exportable"
                && row.ancestry_names.first().is_some_and(|name| name == wing)
                && room.map_or(true, |requested| {
                    row.ancestry_names
                        .get(1)
                        .is_some_and(|name| name == requested)
                })
                && (filter != Some(MemoryListFilter::MissingSubject)
                    || !row.projection.contains_key("subject"))
        })
        .collect::<Vec<_>>())
}
