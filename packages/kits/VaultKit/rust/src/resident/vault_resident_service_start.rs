//! `VaultResidentService::start`: the startup resync, then the vault watcher
//! and the estate-poll thread.

use std::sync::Arc;
use std::thread;

use super::cycle_stage::CycleStage;
use super::service_inner::ServiceInner;
use super::vault_resident_error::VaultResidentError;
use super::vault_resident_service::VaultResidentService;
use super::vault_poll_interval::VAULT_POLL_INTERVAL;

impl VaultResidentService {
    /// Start the service: run a startup resync, then begin watching the vault
    /// and pushing the estate. `Ok` at once while running. The startup resync
    /// (`ServiceInner::startup_resync`) classifies and imports the whole vault,
    /// drains the vault changes made since a snapshot taken before that import
    /// read the vault, then exports the estate, before the watcher starts. The
    /// watcher's first snapshot is the drain's, so a vault change made after
    /// the drain's read is a delta on the first vault check, unless the
    /// startup export writes that note first.
    ///
    /// A poll interval of 0 seconds is refused with
    /// `VaultResidentError::InvalidPollInterval` before anything changes, the
    /// vault poll interval checked first, then the estate poll interval; a
    /// missing vault directory then returns `VaultNotFound`. Either refusal
    /// leaves the service stopped.
    ///
    /// A run that returns before its watcher and estate poll are both running
    /// leaves the service stopped, so the next `start` runs the startup resync
    /// again; a run a `stop` or a later `start` superseded leaves that run's
    /// state alone.
    pub fn start(&self) -> Result<(), VaultResidentError> {
        // Checked before the state lock: the intervals are fixed at
        // construction, so a service holding a zero one never ran.
        VaultResidentError::require_poll_interval(
            VAULT_POLL_INTERVAL,
            self.inner.watcher.poll_interval_seconds,
        )?;
        VaultResidentError::require_poll_interval(
            "estate poll interval",
            self.inner.estate_poll_interval.as_secs(),
        )?;
        let token = {
            let mut state = self.inner.shared.lock();
            if state.running {
                return Ok(());
            }
            if !self.inner.files.is_directory() {
                let path = self.inner.files.vault_path().display().to_string();
                return Err(VaultResidentError::VaultNotFound { path });
            }
            state.running = true;
            state.run_token = state.next_generation();
            self.inner.gate.open();
            state.run_token
        };
        if !self.run_startup(token) {
            let mut state = self.inner.shared.lock();
            if state.run_token == token {
                state.running = false;
                self.inner.gate.close();
            }
        }
        Ok(())
    }

    /// The run `token`'s startup cycle: true once its watcher and estate poll
    /// both run. The cycle's admission drops when this returns.
    fn run_startup(&self, token: u64) -> bool {
        let Some(_admission) = self.inner.gate.acquire() else { return false };
        if !self.inner.is_current(token) {
            return false;
        }
        self.inner.run_hook(CycleStage::StartupResync);
        let baseline = self.inner.files.markdown_modification_times();
        let drained = self.inner.startup_resync(baseline);
        if !self.inner.is_current(token) {
            return false;
        }
        let weak = Arc::downgrade(&self.inner);
        let tick = move || {
            if let Some(inner) = weak.upgrade() {
                inner.check_vault_now();
            }
        };
        // The tick enters the cycle gate and polls the watcher itself, so the
        // watcher never delivers to a change handler. Its starting snapshot is
        // `drained`, the startup window drain's read of the vault.
        self.inner.watcher.start_with_tick(|_, _| {}, Some(Box::new(tick)), Some(drained));
        if !self.inner.is_current(token) {
            self.inner.watcher.stop();
            return false;
        }
        spawn_estate_poll(&self.inner, token);
        true
    }
}

/// Push the estate once every estate-poll interval until the service stops,
/// another run replaces `token`, or the service is dropped. Nothing joins the
/// thread: `stop` wakes it and returns.
fn spawn_estate_poll(inner: &Arc<ServiceInner>, token: u64) {
    let weak = Arc::downgrade(inner);
    let shared = Arc::clone(&inner.shared);
    let interval = inner.estate_poll_interval;
    thread::spawn(move || {
        while shared.wait_for_estate_poll(interval, token) {
            let Some(inner) = weak.upgrade() else { return };
            inner.export_estate_now();
        }
    });
}
