use std::ops::ControlFlow;
use std::sync::{Arc, Mutex};

use genius_locus_kit::brain::duty_queue::{drain_duty_split, DutyKind};
use genius_locus_kit::{EstateCoordinator, EstateHandle, ForegroundGate, GeniusLocusKitError};

use crate::dispatch::wall_now;

use super::duty_debt_suffix::duty_debt_suffix;
use super::duty_drain_line_due::duty_drain_line_due;
use super::duty_failure_line::duty_failure_line;
use super::duty_report_line;
use super::worker_body::WorkerBody;

pub(super) fn duty_drain_body(
    coord: Arc<Mutex<EstateCoordinator>>,
    gate: ForegroundGate,
    handle: EstateHandle,
    kind: DutyKind,
    enqueues: bool,
    secret: Option<String>,
) -> WorkerBody {
    let mut last_remaining = None;
    Box::new(move || {
        let now_ms = wall_now();
        if enqueues {
            let Ok(coordinator) = coord.lock() else {
                return ControlFlow::Continue(());
            };
            match coordinator.enqueue_duty(&handle, kind, now_ms) {
                Ok(_) => {}
                Err(GeniusLocusKitError::EstateNotOpen { .. }) => return ControlFlow::Break(()),
                Err(e) => {
                    eprintln!("{}", duty_failure_line(kind, &format!("{e:?}"), secret.as_deref()));
                    return ControlFlow::Continue(());
                }
            }
        }
        let drained = drain_duty_split(&coord, &gate, &handle, kind, now_ms, |c, r| {
            duty_drain_line_due(last_remaining, r)
                .then(|| c.duty_debt_status(&handle, kind, now_ms).ok())
        });
        match drained {
            Some(Ok((r, due))) => {
                if let Some(status) = due {
                    let suffix = status.map(|s| duty_debt_suffix(&s)).unwrap_or_default();
                    eprintln!("{}{suffix}", duty_report_line::duty_report_line(&r));
                }
                last_remaining = Some(r.remaining_debt);
            }
            Some(Err(GeniusLocusKitError::EstateNotOpen { .. })) => return ControlFlow::Break(()),
            Some(Err(e)) => eprintln!("{}", duty_failure_line(kind, &format!("{e:?}"), secret.as_deref())),
            None => {}
        }
        ControlFlow::Continue(())
    })
}
