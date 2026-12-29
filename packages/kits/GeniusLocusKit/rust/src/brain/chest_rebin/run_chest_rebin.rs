use super::{failure, ChestRebinRan, ChestRebinStep, ChestRebinWork, CHEST_REBIN_SCOPE_SEPARATOR};
use crate::brain::anomaly_flag_sweep::{containers_of, mark_container_dirty, roster_id};
use crate::brain::duty_queue::duty_step_may_continue;
use crate::brain::foreground_gate::ForegroundGate;
use crate::coordinator::GeniusLocusKitError;
use engram_lib::chest_placement;
use queuekit::StreamId;
use std::collections::BTreeSet;

pub(crate) fn run_chest_rebin(work: &ChestRebinWork, gate: &ForegroundGate) -> ChestRebinRan {
    let mut ran = ChestRebinRan { steps: Vec::new(), gave_way: false, error: None };
    let mut rebinned = 0usize;
    for scope in &work.owed {
        if rebinned >= work.limit { break; }
        if !duty_step_may_continue(gate) {
            ran.gave_way = true;
            break;
        }
        match scope_step(work, scope) {
            Ok(step) => {
                if matches!(step, ChestRebinStep::Rebinned(..)) { rebinned += 1; }
                ran.steps.push(step);
            }
            Err(error) => {
                ran.error = Some(error);
                break;
            }
        }
    }
    ran
}

fn scope_step(work: &ChestRebinWork, scope: &str)
    -> Result<ChestRebinStep, GeniusLocusKitError> {
    let Some((wing, room)) = scope.split_once(CHEST_REBIN_SCOPE_SEPARATOR) else {
        return Err(failure(format!("chest re-bin scope {scope:?} names no wing and room")));
    };
    let containers = work.estate.containers_in(wing, room).map_err(failure)?;
    if !containers.iter().any(|c| c.count >= chest_placement::CAPACITY) {
        return Ok(ChestRebinStep::Settled(scope.to_string()));
    }
    let before: BTreeSet<String> = containers.into_iter().map(|c| c.chest_node_id.to_lowercase()).collect();
    work.estate.rebin_room(wing, room, work.now).map_err(failure)?;
    let after = containers_of(&work.estate, wing, room).map_err(failure)?;
    let standing_ids: BTreeSet<String> = after.iter().map(|(c, _)| c.node_id.to_lowercase()).collect();
    let stream = StreamId("anomaly-sweep-checkpoints".into());
    for retired in before.difference(&standing_ids) {
        work.checkpoints.delete(&roster_id(retired), &stream).map_err(failure)?;
    }
    let mut standing = Vec::with_capacity(after.len());
    for (container, _) in after {
        mark_container_dirty(&work.checkpoints, &container, work.now)?;
        standing.push(container);
    }
    Ok(ChestRebinStep::Rebinned(scope.to_string(), standing))
}
