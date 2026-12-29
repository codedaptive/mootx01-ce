use std::sync::atomic::Ordering;

use genius_locus_kit::GeniusLocusKitError;

use super::duty_guard::duty_guard;
use super::host_state::HostState;
use crate::server::redact_estate_secret;
use super::{EstateDutyState, EstateHost, EstateHostOwnership, EstateHostStopReport};

impl EstateHost {
    /// Stops the host. See the `estate_host` module docs for the order. Idempotent: every
    /// call returns the report of the first.
    pub fn stop(&mut self) -> EstateHostStopReport {
        if let Some(report) = &self.report {
            return report.clone();
        }
        // Stopped from the first line rather than the last, so a listing read while
        // the estate is being closed does not report a halting host as running.
        *duty_guard(&self.duty) = EstateDutyState::Stopped;
        // 1. One latch stops the governor loop and every worker's loop and
        //    wakes every sleeper.
        self.halt.stop();

        // 2. Workers first, then the governor. A worker paying a claim
        //    finishes it; none begins another.
        let mut workers_joined = 0;
        for worker in self.workers.drain(..) {
            if worker.join().is_err() {
                eprintln!("AriaResident estate host: a worker thread panicked");
            }
            workers_joined += 1;
        }
        if let Some(mut governor) = self.governor.take() {
            if let Err(message) = governor.stop_and_join() {
                eprintln!(
                    "AriaResident estate host: governor thread: {}",
                    redact_estate_secret(&message, self.config.connection_secret.as_deref())
                );
            }
        }
        let live_workers_at_close = self.live.load(Ordering::SeqCst);

        // 3. Close the estate, host-owned only. The guard is dropped before
        //    anything below joins a thread that takes the same lock.
        let mut closed = false;
        let mut close_error = None;
        // Whether the estate is closed (or was never ours to keep open) after
        // this step, which is what lets the marker go.
        let mut estate_ended = false;
        if self.config.ownership == EstateHostOwnership::Host {
            let outcome = {
                // A poisoned lock means some thread panicked while holding
                // it. The close must still run (it releases storage), so take
                // the guard from the poison error rather than skip the close.
                let mut coordinator = match self.estate.coord.lock() {
                    Ok(guard) => guard,
                    Err(poisoned) => poisoned.into_inner(),
                };
                coordinator.close(&self.estate.handle)
            };
            match outcome {
                Ok(()) => {
                    closed = true;
                    estate_ended = true;
                }
                // Someone else closed it first: nothing failed and nothing is
                // left open.
                Err(GeniusLocusKitError::EstateNotOpen { .. }) => estate_ended = true,
                Err(error) => {
                    close_error = Some(redact_estate_secret(
                        &format!("{error:?}"),
                        self.config.connection_secret.as_deref(),
                    ))
                }
            }
        }

        // 4. Stragglers that resolve only after the close. The matrix launch
        //    thread waits on a refresh ticket; the close cancels the refresh,
        //    so the wait ends. It is joined only when this stop ended the
        //    estate, by closing it or by finding it already not open: a
        //    caller-owned estate keeps its refresh running, and a failed close
        //    cancels nothing, so a join would wait on the whole refresh.
        if let Some(matrix) = self.matrix.take() {
            if estate_ended {
                if matrix.join().is_err() {
                    eprintln!("AriaResident estate host: the matrix launch thread panicked");
                }
            }
            // Otherwise the handle drops here and the thread detaches.
        }
        if self.config.ownership == EstateHostOwnership::Host && self.recall_scorer_activated {
            crate::recall_token_scorer_registry::deactivate(&self.estate.handle);
            self.recall_scorer_activated = false;
        }

        // 5. The marker goes only when the estate is no longer open, so a
        //    marker never disappears while the estate is still live.
        if self.marker_written && estate_ended {
            if let Some(marker) = &self.config.marker {
                if let Err(error) = std::fs::remove_file(&marker.path) {
                    if error.kind() != std::io::ErrorKind::NotFound {
                        eprintln!(
                            "AriaResident estate host: cannot remove the estate marker {}: {error}",
                            marker.path.display()
                        );
                    }
                }
            }
            self.marker_written = false;
        }

        self.state = HostState::Stopped;
        let report = EstateHostStopReport { workers_joined, live_workers_at_close, closed, close_error };
        self.report = Some(report.clone());
        report
    }
}
