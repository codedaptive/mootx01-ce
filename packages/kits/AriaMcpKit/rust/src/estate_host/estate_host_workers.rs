use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Duration;

use super::host_state::HostState;
use super::live_guard::LiveGuard;
use crate::server::redact_estate_secret;
use super::worker_body::WorkerBody;
use super::EstateHost;

impl EstateHost {
    /// Test seam: adds one extra worker whose `body` runs once per iteration,
    /// then sleeps `duty_cadence_secs` through the same interruptible sleep
    /// the real workers use. Added before start it starts with the other
    /// workers; added while running it starts at once; added after stop it is
    /// dropped. The body is one claim: stop never interrupts it. A body that
    /// returns `Break` ends its worker as `spawn_worker` describes.
    pub fn add_test_worker(&mut self, body: WorkerBody) {
        match self.state {
            HostState::NotStarted => self.pending_test_workers.push(body),
            HostState::Running => {
                let cadence = self.duty_cadence();
                if let Err(message) = self.spawn_worker("estate-host-test".to_owned(), cadence, body) {
                    eprintln!(
                        "AriaResident estate host: {}",
                        redact_estate_secret(&message, self.config.connection_secret.as_deref())
                    );
                }
            }
            HostState::Stopped => {}
        }
    }

    /// Spawns one worker loop: run `body` (one claim), sleep `cadence`
    /// through the shared stop signal, and leave the loop as soon as the
    /// signal is latched or the body returns `Break` (its estate is no longer
    /// open). The signal is checked at the top of every iteration, so a stop
    /// lands between claims. On either exit the thread's `LiveGuard` gives
    /// back its live count.
    pub(super) fn spawn_worker(&mut self, name: String, cadence: Duration, mut body: WorkerBody) -> Result<(), String> {
        let halt = self.halt.clone();
        let live = Arc::clone(&self.live);
        // Counted before the thread starts so the count is exact the moment
        // `start` returns; the thread's guard gives it back on exit.
        live.fetch_add(1, Ordering::SeqCst);
        let guard_counter = Arc::clone(&live);
        let spawned = std::thread::Builder::new().name(name.clone()).spawn(move || {
            let _live = LiveGuard(guard_counter);
            while !halt.is_stopped() {
                if body().is_break() {
                    break;
                }
                if halt.wait_timeout(cadence) {
                    break;
                }
            }
        });
        match spawned {
            Ok(handle) => {
                self.workers.push(handle);
                #[cfg(feature = "test-seams")]
                if let Some(probe) = &self.launch_probe {
                    probe(&super::launch_step::LaunchStep::WorkerSpawned(name));
                }
                Ok(())
            }
            Err(error) => {
                live.fetch_sub(1, Ordering::SeqCst);
                Err(format!("cannot spawn the worker {name}: {error}"))
            }
        }
    }
}
