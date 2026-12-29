// maintenance_cycle/maintenance_substrate_reader.rs
//
// The `MaintenanceSubstrateReader` trait.

use genius_locus_kit::VerbDispatchError;

use super::MaintenanceScan;

/// Read seam: yields the gathered scan inputs for one cycle, or the estate
/// read error that stopped the scan.
pub trait MaintenanceSubstrateReader {
    fn scan(&self) -> Result<MaintenanceScan, VerbDispatchError>;
}
