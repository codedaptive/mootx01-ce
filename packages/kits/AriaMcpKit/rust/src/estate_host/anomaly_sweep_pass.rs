//! One pass of the resident anomaly-sweep duty, split around the coordinator
//! lock.
//!
//! The sweep's first scoring of a container is a square (bounded at a chest of
//! 500, ADR-026), so the claim and the settle run under the coordinator lock
//! but the scoring runs with the lock released. Scoring under the lock would
//! stall every other worker for the length of the scoring.

use std::sync::Mutex;

use genius_locus_kit::brain::anomaly_flag_sweep::{anomaly_sweep_score, AnomalySweepWork};
use genius_locus_kit::brain::duty_census::DutyDebtStatus;
use genius_locus_kit::brain::duty_queue::DutyKind;
use genius_locus_kit::{EstateCoordinator, EstateHandle, GeniusLocusKitError};
use queuekit::JobId;

use crate::dispatch::wall_now;

use super::anomaly_sweep_line::anomaly_sweep_line;
use super::duty_debt_suffix::duty_debt_suffix;

const KIND: DutyKind = DutyKind::AnomalySweep;

enum Claim {
    Skip,
    Empty { status: DutyDebtStatus },
    Batch { jobs: Vec<JobId>, work: AnomalySweepWork },
}

pub fn anomaly_sweep_pass(
    coord: &Mutex<EstateCoordinator>,
    handle: &EstateHandle,
    last_remaining: &mut Option<usize>,
) -> Result<(), GeniusLocusKitError> {
    let (jobs, work) = match claim_and_prepare(coord, handle)? {
        Claim::Skip => return Ok(()),
        Claim::Empty { status } => {
            report(last_remaining, 0, &status);
            return Ok(());
        }
        Claim::Batch { jobs, work } => (jobs, work),
    };
    let scored = anomaly_sweep_score(&work, wall_now());
    let Ok(coordinator) = coord.lock() else {
        return Ok(());
    };
    let now_ms = wall_now();
    let paid = match &scored {
        Ok(containers) => coordinator
            .anomaly_sweep_settle(handle, containers, now_ms)
            .unwrap_or(0),
        Err(_) => 0,
    };
    for job in &jobs {
        coordinator.complete_duty_job(handle, job, scored.is_ok());
    }
    scored?;
    let status = debt_status(&coordinator, handle, now_ms)?;
    if paid > 0 && status.payable > 0 {
        coordinator.enqueue_duty(handle, KIND, now_ms)?;
    }
    report(last_remaining, paid, &status);
    Ok(())
}

fn report(last_remaining: &mut Option<usize>, paid: usize, status: &DutyDebtStatus) {
    if let Some(line) = anomaly_sweep_line(last_remaining, paid, status.owed) {
        eprintln!("{line}{}", duty_debt_suffix(status));
    }
}

fn debt_status(
    coordinator: &EstateCoordinator,
    handle: &EstateHandle,
    now_ms: i64,
) -> Result<DutyDebtStatus, GeniusLocusKitError> {
    match coordinator.duty_debt_status(handle, KIND, now_ms) {
        Err(e @ GeniusLocusKitError::EstateNotOpen { .. }) => Err(e),
        debt => Ok(debt.unwrap_or(DutyDebtStatus { owed: 0, payable: 0, stop_reason: None })),
    }
}

fn claim_and_prepare(coord: &Mutex<EstateCoordinator>, handle: &EstateHandle) -> Result<Claim, GeniusLocusKitError> {
    let Ok(coordinator) = coord.lock() else {
        return Ok(Claim::Skip);
    };
    let now_ms = wall_now();
    coordinator.enqueue_duty(handle, KIND, now_ms)?;
    if coordinator.foreground_gate().is_busy() {
        let status = debt_status(&coordinator, handle, now_ms)?;
        return Ok(Claim::Empty { status });
    }
    let jobs = coordinator.claim_duty_jobs(handle, KIND, now_ms)?;
    if jobs.is_empty() {
        let status = debt_status(&coordinator, handle, now_ms)?;
        return Ok(Claim::Empty { status });
    }
    let limit = coordinator.duty_limits(handle).anomaly_sweep_chests;
    match coordinator.anomaly_sweep_prepare(handle, limit, now_ms) {
        Ok(work) => Ok(Claim::Batch { jobs, work }),
        Err(e) => {
            for job in &jobs {
                coordinator.complete_duty_job(handle, job, false);
            }
            Err(e)
        }
    }
}
