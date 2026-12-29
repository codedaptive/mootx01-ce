use crate::estate_types::LatticeAnchor;
// Bit-field extraction goes through the conformance-gated substrate-kernel
// primitive (the same one `association_operational.rs` uses); do not
// reimplement shift/mask math.
use substrate_kernel::bit_field;

use super::{DriftSeverity, LearnMode, LearnedReference, LearnedReferenceSource, RefreshPolicy};

// MARK: - Operational axes (cookbook §2.4, temporal-dominant)
//
//   bits 0–5    refresh_policy   (scale-gapped, raws 0/16/24/32/48/56)
//   bits 6–11   drift_severity   (scale-gapped, raws 0/16/32/48)
//   bit  12     mode             (1 bit, 0=byReference 1=byIngestion)
//   bits 13–18  source           (contiguous, raws 0…5)
//   bits 19–63  reserved

impl LearnedReference {
    /// Construct a learned reference with all-zero bitmaps. Callers that need
    /// non-default bitmaps or the optional tombstone fields set those struct
    /// fields directly.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: String,
        source_catalog_id: String,
        handle: String,
        lattice_anchor: LatticeAnchor,
        added_by: String,
        filed_at: i64,
    ) -> Self {
        LearnedReference {
            id,
            source_catalog_id,
            handle,
            lattice_anchor,
            adjective_bitmap: 0,
            operational_bitmap: 0,
            provenance_bitmap: 0,
            added_by,
            filed_at,
            tombstoned_at: None,
            removed_by_batch: None,
        }
    }

    // Operational accessors decode the bit layout documented above.
    // Bit-field extraction goes through the conformance-gated
    // `substrate_kernel::bit_field` primitive; do not reimplement shift/mask math.

    /// Refresh policy (bits 0–5).
    pub fn refresh_policy(&self) -> RefreshPolicy {
        RefreshPolicy::from_raw(bit_field::extract_field(self.operational_bitmap, 0, 6))
    }

    /// Drift severity (bits 6–11).
    pub fn drift_severity(&self) -> DriftSeverity {
        DriftSeverity::from_raw(bit_field::extract_field(self.operational_bitmap, 6, 6))
    }

    /// Learn mode (bit 12). A single-bit field decoded as a 1-bit slice.
    pub fn mode(&self) -> LearnMode {
        if bit_field::extract_field(self.operational_bitmap, 12, 1) != 0 {
            LearnMode::ByIngestion
        } else {
            LearnMode::ByReference
        }
    }

    /// Acquisition source (bits 13–18).
    pub fn acquisition_source(&self) -> LearnedReferenceSource {
        LearnedReferenceSource::from_raw(bit_field::extract_field(self.operational_bitmap, 13, 6))
    }
}
