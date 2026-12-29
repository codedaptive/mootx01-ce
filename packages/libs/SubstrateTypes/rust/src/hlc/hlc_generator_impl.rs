use super::{HLCError, HLCGenerator, HLC};

impl HLCGenerator {
    /// Generator for `node_id` with zeroed state: no prior timestamps.
    pub fn new(node_id: i32) -> Self {
        Self { node_id, last_physical: 0, last_logical: 0 }
    }

    /// Generator resuming from a known `(last_physical, last_logical)` pair.
    pub fn with_state(node_id: i32, last_physical: i64, last_logical: i32) -> Self {
        Self { node_id, last_physical, last_logical }
    }

    /// Generate a timestamp for a locally-originated event. `now`
    /// is the current wall-clock time in milliseconds.
    ///
    /// The result is strictly greater than every stamp this generator has
    /// emitted. When the counter is exhausted within a millisecond the
    /// stamp carries into the next one (`HLC::advanced`), so the physical
    /// part may run ahead of the wall clock.
    ///
    /// Returns `HLCError::CounterExhausted` only when the generator's last
    /// stamp is `(i64::MAX, i32::MAX)`. On `Err` no stamp is emitted and
    /// the generator state is unchanged.
    pub fn send(&mut self, now: i64) -> Result<HLC, HLCError> {
        let next = if now > self.last_physical {
            HLC::new(now, 0, self.node_id)
        } else {
            self.current_time().advanced()?
        };
        self.last_physical = next.physical_time;
        self.last_logical = next.logical_count;
        Ok(next)
    }

    /// Update local state from a remote timestamp received over
    /// the network (e.g. CloudKit sync), then generate the local
    /// timestamp at which we processed the receive. `now` is our
    /// current wall-clock.
    ///
    /// The result is strictly greater than every stamp this generator has
    /// emitted and strictly greater than `remote`. When the counter at the
    /// largest physical time is exhausted the stamp carries into the next
    /// millisecond (`HLC::advanced`), so the physical part may run ahead of
    /// the wall clock.
    ///
    /// Returns `HLCError::CounterExhausted` only when the stamp to advance
    /// from is `(i64::MAX, i32::MAX)`. On `Err` no stamp is emitted and the
    /// generator state is unchanged.
    pub fn receive(&mut self, remote: &HLC, now: i64) -> Result<HLC, HLCError> {
        let max_physical = self.last_physical.max(remote.physical_time).max(now);
        let local_wins = max_physical == self.last_physical;
        let remote_wins = max_physical == remote.physical_time;
        let next = match (local_wins, remote_wins) {
            (true, true) => HLC::new(
                max_physical,
                self.last_logical.max(remote.logical_count),
                self.node_id,
            )
            .advanced()?,
            (true, false) => self.current_time().advanced()?,
            (false, true) => HLC::new(max_physical, remote.logical_count, self.node_id).advanced()?,
            // max_physical == now: physical advanced past both.
            (false, false) => HLC::new(now, 0, self.node_id),
        };
        // Assigned only once the successor exists, so a refusal leaves the
        // state untouched. Both fields come from `next`: a carry moves
        // physical time past the largest one seen.
        self.last_physical = next.physical_time;
        self.last_logical = next.logical_count;
        Ok(next)
    }

    /// Read-only snapshot of the current generator state.
    pub fn current_time(&self) -> HLC {
        HLC::new(self.last_physical, self.last_logical, self.node_id)
    }
}
