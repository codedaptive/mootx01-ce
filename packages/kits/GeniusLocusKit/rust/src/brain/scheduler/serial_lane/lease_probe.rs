// The lane's GC sweep of stale in-flight jobs, and its test-only views of the
// drain lease and signals queue.

use queuekit::DrainLease;

use super::{signal_stream_id, Dispatcher, SerialLaneScheduler, SignalsQueue};

impl<D: Dispatcher> SerialLaneScheduler<D> {
    /// Return stale in-flight signals jobs to new when no live drainer holds
    /// the signals lease. Returns the reclaimed count; errors are logged.
    /// In-memory lanes and lanes built with `new` have no probe and return zero.
    ///
    /// NeuronKit's autonomic governor calls this from its gc sweep, on the lane
    /// it minted with `for_estate`, when that lane exists.
    pub fn sweep_stale_in_flight(&self, now_epoch_secs: f64) -> usize {
        let Some(probe) = &self.signals_probe else {
            return 0;
        };
        if probe.is_held_by_other(now_epoch_secs) {
            return 0;
        }
        match self.queue.reclaim_in_flight_for_stream(&signal_stream_id()) {
            Ok(n) => n,
            Err(e) => {
                eprintln!("SerialLaneScheduler: signals reclaim failed: {:?}", e);
                0
            }
        }
    }

    /// Whether this lane was constructed with a drain lease.
    #[cfg(any(test, feature = "test-seams"))]
    pub fn has_drain_lease(&self) -> bool {
        self.drain_lease.is_some()
    }

    /// The lane's actual drain lease, exposed only for test setup and inspection.
    #[cfg(any(test, feature = "test-seams"))]
    pub fn drain_lease(&self) -> Option<&DrainLease> {
        self.drain_lease.as_ref()
    }

    /// The signals queue, exposed only for test setup and inspection.
    #[cfg(any(test, feature = "test-seams"))]
    pub fn signals_queue(&self) -> &SignalsQueue {
        &self.queue
    }
}
