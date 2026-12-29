// estate_maintenance_reader/estate_maintenance_reader_impl.rs
//
// Inherent impl of `EstateMaintenanceReader`.

use genius_locus_kit::{EstateCoordinator, EstateHandle};

use super::EstateMaintenanceReader;
use super::maintenance_scan_cap::MAINTENANCE_SCAN_CAP;

impl<'a> EstateMaintenanceReader<'a> {
    /// Construct the adapter over the addressed estate.
    ///
    /// `now_epoch_ms` is the caller's clock in epoch milliseconds, used for row ages.
    pub fn new(
        coordinator: &'a EstateCoordinator,
        handle: &'a EstateHandle,
        now_epoch_ms: i64,
    ) -> Self {
        EstateMaintenanceReader {
            coordinator,
            handle,
            now_ms: now_epoch_ms,
            scan_cap: MAINTENANCE_SCAN_CAP,
        }
    }
}
