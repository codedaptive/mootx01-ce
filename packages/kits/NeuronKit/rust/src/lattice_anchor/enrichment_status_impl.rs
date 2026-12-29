// lattice_anchor/enrichment_status_impl.rs
//
// Inherent impl of `EnrichmentStatus`.

use super::EnrichmentStatus;

impl EnrichmentStatus {
    pub const fn raw(self) -> u8 {
        self as u8
    }
}
