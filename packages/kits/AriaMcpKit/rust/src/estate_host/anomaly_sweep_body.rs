use std::ops::ControlFlow;
use std::sync::{Arc, Mutex};

use genius_locus_kit::brain::duty_queue::DutyKind;
use genius_locus_kit::{EstateCoordinator, EstateHandle, GeniusLocusKitError};

use super::anomaly_sweep_pass;
use super::duty_failure_line::duty_failure_line;
use super::worker_body::WorkerBody;

pub(super) fn anomaly_sweep_body(
    coord: Arc<Mutex<EstateCoordinator>>,
    handle: EstateHandle,
    secret: Option<String>,
) -> WorkerBody {
    let mut last_remaining = None;
    Box::new(move || {
        match anomaly_sweep_pass::anomaly_sweep_pass(&coord, &handle, &mut last_remaining) {
            Ok(()) => {}
            Err(GeniusLocusKitError::EstateNotOpen { .. }) => return ControlFlow::Break(()),
            Err(e) => {
                eprintln!("{}", duty_failure_line(DutyKind::AnomalySweep, &format!("{e:?}"), secret.as_deref()))
            }
        }
        ControlFlow::Continue(())
    })
}
