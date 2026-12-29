//! brain/chest_rebin.rs — the chest re-bin duty (ADR-026; GENIUSLOCUSKIT_SPEC
//! § DUTY_LIFECYCLE "Chest re-bin is a Class B duty", LocusKit spec § 12).
//!
//! A room is owed a re-bin when any of its containers (a chest, or the room
//! itself while it holds drawers directly) is at or above
//! `chest_placement::CAPACITY`. One batch re-bins `chest_rebin_batch` such
//! rooms whole through `Estate::rebin_room`: one sort, one transaction, one
//! audit event. Afterwards the room's anomaly rosters are reconciled: rows
//! of containers the re-bin retired are deleted, and every container still
//! standing is marked owed so the sweep re-reads its membership. New chests
//! have no row and are owed by construction.
//!
//! The anomaly sweep never scores a container at capacity (it skips it and
//! leaves it to this duty), so `mootx01 drain` settles this duty before the
//! sweep and a finished estate has no oversized container.

mod chest_rebin_ran;
mod chest_rebin_step;
mod chest_rebin_work;
mod estate_coordinator_commit_chest_rebin;
mod estate_coordinator_prepare_chest_rebin_work;
mod run_chest_rebin;

pub(crate) use chest_rebin_ran::ChestRebinRan;
use chest_rebin_step::ChestRebinStep;
pub(crate) use chest_rebin_work::ChestRebinWork;
pub(crate) use run_chest_rebin::run_chest_rebin;

use crate::coordinator::{EstateCoordinator, GeniusLocusKitError};
use crate::handle::EstateHandle;
use engram_lib::chest_placement;

fn failure(error: impl std::fmt::Display) -> GeniusLocusKitError {
    GeniusLocusKitError::UnderlyingEstateFailure { reason: error.to_string() }
}

impl EstateCoordinator {
    /// The rooms owed a re-bin: any container at or above capacity. `None` when the walk gave way
    /// to foreground work before it finished.
    pub fn chest_rebin_owed_rooms(&self, handle: &EstateHandle) -> Result<Option<Vec<(String, String)>>, GeniusLocusKitError> {
        let estate = self.estate_for_verb(handle).map_err(failure)?;
        let mut owed = Vec::new();
        for entry in estate.room_level_fingerprints().map_err(failure)? {
            if self.duty_count_gives_way() {
                return Ok(None);
            }
            let containers = estate.containers_in(&entry.wing, &entry.room).map_err(failure)?;
            if containers.iter().any(|c| c.count >= chest_placement::CAPACITY) {
                owed.push((entry.wing, entry.room));
            }
        }
        Ok(Some(owed))
    }

    pub fn run_chest_rebin_batch(&self, handle: &EstateHandle, limit: usize, now: i64) -> Result<usize, GeniusLocusKitError> {
        let work = self.prepare_chest_rebin_work(handle, limit, now)?;
        self.commit_chest_rebin(handle, run_chest_rebin(&work, &self.foreground_gate.clone()))
    }
}

const CHEST_REBIN_SCOPE_SEPARATOR: char = '\u{1F}';

pub(crate) fn chest_rebin_scope(wing: &str, room: &str) -> String {
    format!("{wing}{CHEST_REBIN_SCOPE_SEPARATOR}{room}")
}
