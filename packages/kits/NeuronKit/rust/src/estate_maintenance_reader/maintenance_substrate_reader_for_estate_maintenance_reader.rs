// estate_maintenance_reader/maintenance_substrate_reader_for_estate_maintenance_reader.rs
//
// `MaintenanceSubstrateReader` for `EstateMaintenanceReader`.

use genius_locus_kit::VerbDispatchError;

use crate::maintenance_cycle::{MaintenanceScan, MaintenanceSubstrateReader};

use super::EstateMaintenanceReader;
use super::build_scan::build_scan;

impl<'a> MaintenanceSubstrateReader for EstateMaintenanceReader<'a> {
    /// Build the `MaintenanceScan` by reading the estate at call time.
    ///
    /// Drawer corpus is bounded to `scan_cap` rows (B-10a:
    /// internal read, no trace rows), except the I-3 forbidden-combination ids
    /// and the QID-pending retry batch, which are drawn from every drawer in
    /// the estate. Reference drift is computed from all
    /// non-tombstoned learned references via `drift_severity` bitmap decoding,
    /// and the audit verdict from a read-only chain verification (see module comment).
    /// Returns the first failed coordinator read's `VerbDispatchError`.
    fn scan(&self) -> Result<MaintenanceScan, VerbDispatchError> {
        build_scan(self.coordinator, self.handle, self.now_ms, self.scan_cap)
    }
}
