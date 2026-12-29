use std::sync::Arc;
use std::time::Duration;
use super::MootAIModelChild;

impl MootAIModelChild {

    /// Callers waiting for a free slot on their model's chip (tests).
    #[cfg(test)]
    pub(crate) fn requests_waiting_for_slot(&self) -> usize { self.read(|st| st.waiting_for_slot) }

    /// Starts waiting for a pending stop's child to be reaped (tests).
    #[cfg(test)]
    pub(crate) fn watchdog_timeouts(&self) -> Vec<Option<Duration>> {
        self.read(|st| {
            let mut entries: Vec<_> = st.in_flight.iter().map(|(id, entry)| (*id, entry.watchdog)).collect();
            entries.sort_by_key(|(id, _)| *id);
            entries.into_iter().map(|(_, watchdog)| watchdog).collect()
        })
    }

    #[cfg(test)]
    pub(crate) fn starts_waiting_for_stop(&self) -> usize { self.read(|st| st.starts_waiting_for_stop) }

    /// Stops pending (`State.stops_pending`): raised from a stop's start until
    /// its child is reaped, which is past the reap deadline too (tests, S-196).
    #[cfg(test)]
    pub(crate) fn stops_pending(&self) -> usize { self.read(|st| st.stops_pending) }

    /// Test seam: the one length that is both the graceful exit period (from
    /// the stop request) and the reap deadline (from the kill) of the stops
    /// that begin after this call (S-196). The seam exists because the
    /// production period, `GRACEFUL_EXIT`, is five seconds.
    #[cfg(test)]
    pub(crate) fn set_graceful_exit(&self, within: Duration) {
        let mut st = self.lock();
        st.graceful_exit = Some(within);
        self.release(st);
    }

    /// Test seam: `hold` reads "still running" for every poll of a stop's kill
    /// phase while it returns true, so the test decides when that reap ends. It
    /// applies to the stops that begin after this call. The seam exists only
    /// because no real child survives SIGKILL long enough to reach an expired
    /// reap deadline.
    #[cfg(test)]
    pub(crate) fn set_reap_hold(&self, hold: Arc<dyn Fn() -> bool + Send + Sync>) {
        let mut st = self.lock();
        st.reap_hold = Some(hold);
        self.release(st);
    }
}
