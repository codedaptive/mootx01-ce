// brain/anomaly_flag_sweep/roster_rows.rs — the sweep's checkpoint stream:
// the cursor and roster rows, their reads and writes, and the shared error map.

use queuekit::{JobId, QueueCheckpointStore, StreamId, HLC};
use serde::{Deserialize, Serialize};
use substrate_ml::cohesion_roster::{CohesionRoster, RosterEntry};

use super::{roster_id, AnomalyContainer};
use crate::coordinator::GeniusLocusKitError;

// ─── Checkpoint rows ────────────────────────────────────────────────────────

/// Checkpoint stream for the incremental sweep: one `cursor` row (the last
/// audit HLC folded into container dirtiness) and one roster row per
/// container keyed by its node id. Lives in the estate's queue database
/// beside the other duty state; no schema, no migration. A container with
/// no row has never been scored and is owed.
pub(super) fn stream() -> StreamId {
    StreamId("anomaly-sweep-checkpoints".into())
}
pub(super) fn cursor_id() -> JobId {
    JobId("cursor".into())
}
/// Audit events folded per debt read; bounded so a burst of writes costs a
/// few passes, never one long one.
pub(super) const AUDIT_FOLD: usize = 2_000;

/// The cursor HLC stored as three ints (the HLC type's own serde is behind a
/// feature, so the row keeps this fixed shape).
#[derive(Serialize, Deserialize)]
pub(super) struct Cursor {
    pub(super) physical_time: i64,
    pub(super) logical_count: i32,
    pub(super) node_id: i32,
}

/// The roster row: the container, its room, whether
/// a write touched it since its last scoring, and the exact integer sums of
/// its members. `roster.entries` is the truth every pass reconciles against.
#[derive(Serialize, Deserialize)]
pub(super) struct RosterRow {
    pub(super) container: String,
    pub(super) wing: String,
    pub(super) room: String,
    pub(super) dirty: bool,
    pub(super) roster: RosterJson,
}
#[derive(Serialize, Deserialize, Default)]
pub(super) struct RosterJson {
    entries: Vec<EntryJson>,
}
#[derive(Serialize, Deserialize)]
struct EntryJson {
    id: String,
    digest: String,
    sum: i64,
}
impl RosterJson {
    pub(super) fn from_roster(roster: &CohesionRoster) -> Self {
        Self {
            entries: roster
                .entries()
                .iter()
                .map(|e| EntryJson { id: e.id.clone(), digest: e.digest.clone(), sum: e.sum })
                .collect(),
        }
    }
    pub(super) fn to_roster(&self) -> CohesionRoster {
        CohesionRoster::new(
            self.entries
                .iter()
                .map(|e| RosterEntry { id: e.id.clone(), digest: e.digest.clone(), sum: e.sum })
                .collect(),
        )
    }
}

pub(super) fn stamp(now: i64) -> HLC {
    HLC { physical_time: now, logical_count: 0, node_id: 0 }
}
pub(super) fn failure(error: impl std::fmt::Display) -> GeniusLocusKitError {
    GeniusLocusKitError::UnderlyingEstateFailure { reason: error.to_string() }
}

pub(super) fn read_roster(checkpoints: &QueueCheckpointStore, container_node_id: &str) -> Result<(Option<Vec<u8>>, Option<RosterRow>), GeniusLocusKitError> {
    let data = checkpoints.read(&roster_id(container_node_id), &stream()).map_err(failure)?;
    let row = match &data {
        Some(bytes) => Some(serde_json::from_slice::<RosterRow>(bytes).map_err(failure)?),
        None => None,
    };
    Ok((data, row))
}

pub(super) fn write_roster(checkpoints: &QueueCheckpointStore, expected: Option<&[u8]>, row: &RosterRow, now: i64) -> Result<(), GeniusLocusKitError> {
    checkpoints
        .compare_and_swap(&roster_id(&row.container), &stream(), expected,
            &serde_json::to_vec(row).map_err(failure)?, stamp(now))
        .map_err(failure)?;
    Ok(())
}

pub(crate) fn mark_container_dirty(checkpoints: &QueueCheckpointStore, container: &AnomalyContainer, now: i64) -> Result<(), GeniusLocusKitError> {
    let (data, existing) = read_roster(checkpoints, &container.node_id)?;
    let mut row = existing.unwrap_or_else(|| RosterRow {
        container: container.node_id.to_lowercase(),
        wing: container.wing.clone(),
        room: container.room.clone(),
        dirty: true,
        roster: RosterJson::default(),
    });
    row.dirty = true;
    write_roster(checkpoints, data.as_deref(), &row, now)
}
