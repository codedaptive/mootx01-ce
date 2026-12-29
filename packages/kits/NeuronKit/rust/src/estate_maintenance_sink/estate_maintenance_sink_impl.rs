// estate_maintenance_sink/estate_maintenance_sink_impl.rs
//
// Inherent impl of `EstateMaintenanceSink`.

use genius_locus_kit::{EstateCoordinator, EstateHandle};

use super::EstateMaintenanceSink;

impl<'a> EstateMaintenanceSink<'a> {
    /// Construct a sink that writes to the estate `handle` addresses through
    /// `coord`, with timestamps at `now`.
    ///
    /// `now` is explicit for determinism per the fleet rule; callers supply
    /// the epoch-millisecond timestamp for proposal and diary rows.
    pub fn new(coord: &'a EstateCoordinator, handle: EstateHandle, now: i64) -> Self {
        Self {
            coord,
            handle,
            now,
            id_counter: 0,
            write_errors: Vec::new(),
        }
    }

    /// Generate a deterministic row ID of the form `maintenance-<now>-<counter>`.
    /// `now` is epoch milliseconds. Increments the counter on each call so
    /// successive calls within a cycle produce distinct IDs.
    pub(super) fn next_id(&mut self) -> String {
        let id = format!("maintenance-{}-{}", self.now, self.id_counter);
        self.id_counter += 1;
        id
    }

    /// The deterministic id of a system-state proposal about `target`:
    /// `maintenance-<now>-<target>`.
    pub(super) fn system_state_id(&self, target: &str) -> String {
        format!("maintenance-{}-{}", self.now, target)
    }
}
