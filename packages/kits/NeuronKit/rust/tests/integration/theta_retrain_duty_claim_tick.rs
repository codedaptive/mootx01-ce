// `Estate`'s tick helpers: tick the governor with a `Metrics` sink installed, optionally holding the retrain claim
// lease, and return the metric names it emitted.
use std::sync::{Arc, Mutex};
use std::time::{Duration, UNIX_EPOCH};

use intellectus_lib::{Intellectus, NoOpSink, StatsSink};
use neuron_kit::autonomic_governor::AutonomicGovernor;
use queuekit::DrainLease;

use crate::theta_retrain_duty_claim_support::{Estate, Metrics};

// Intellectus's sink is process-global, so the binary's ticks are serialised to keep each test's metrics its own.
static TELEMETRY_LOCK: Mutex<()> = Mutex::new(());

impl Estate {
    pub(super) fn tick_theta(&self) -> Vec<String> {
        self.tick(&mut self.governor(), 1_700_000_000)
    }

    pub(super) fn claim_lease(&self) -> DrainLease {
        DrainLease::new(self.queue().1.parent().unwrap(), "duty-claim-retrain-basis",
            format!("pid-{}-live-claimer", std::process::id()))
    }

    pub(super) fn tick(&self, governor: &mut AutonomicGovernor, seconds: u64) -> Vec<String> {
        let _guard = TELEMETRY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        self.tick_locked(governor, seconds)
    }

    /// Ticks with `lease` held as another live claimer. The stamp is taken after the wait for TELEMETRY_LOCK, so
    /// that wait never ages it past QueueKit's TTL; the time the governor spends before its own claim still counts.
    pub(super) fn tick_holding_claim(&self, governor: &mut AutonomicGovernor, seconds: u64, lease: &DrainLease)
        -> Vec<String> {
        let _guard = TELEMETRY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        assert!(lease.try_acquire(queuekit::wall_now_secs()));
        self.tick_locked(governor, seconds)
    }

    fn tick_locked(&self, governor: &mut AutonomicGovernor, seconds: u64) -> Vec<String> {
        let metrics = Arc::new(Metrics(Mutex::new(Vec::new()), Arc::clone(&self.coord), self.handle.clone()));
        Intellectus::install(Arc::clone(&metrics) as Arc<dyn StatsSink>);
        Intellectus::set_enabled(true);
        governor.tick(UNIX_EPOCH + Duration::from_secs(seconds));
        Intellectus::set_enabled(false);
        Intellectus::install(Arc::new(NoOpSink));
        {
            let samples = metrics.0.lock().unwrap();
            samples.clone()
        }
    }
}
