// handle/estate_handle.rs — the EstateHandle value type and its validating
// constructor.

use super::EstateUuid;
use crate::coordinator::GeniusLocusKitError;

/// Identifies one estate opened through the coordinator. Cloneable
/// and hashable so it can serve as a registry key.
///
/// A handle is **not** the estate. Closing an estate invalidates the
/// handle: subsequent coordinator lookups return
/// `GeniusLocusKitError::EstateNotOpen`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EstateHandle {
    /// Stable estate identifier from the manifest.
    pub estate_uuid: EstateUuid,

    /// Zoom-window lower bound from the manifest. Cached on the
    /// handle so the lattice-overlap predicate avoids re-reading
    /// the manifest on every fan-out call. Per
    /// GENIUSLOCUSKIT_SPEC § 5 B-4.
    pub zoom_window_low: i64,

    /// Zoom-window upper bound from the manifest.
    pub zoom_window_high: i64,
}

impl EstateHandle {
    /// Construct a handle from manifest fields, validating the zoom
    /// window. Returns `Err(InvalidManifest)` when `low > high`.
    pub fn new(
        estate_uuid: EstateUuid,
        zoom_window_low: i64,
        zoom_window_high: i64,
    ) -> Result<Self, GeniusLocusKitError> {
        if zoom_window_low > zoom_window_high {
            return Err(GeniusLocusKitError::InvalidManifest {
                key: "zoom_window".into(),
                detail: format!(
                    "low ({}) must be <= high ({})",
                    zoom_window_low, zoom_window_high
                ),
            });
        }
        Ok(EstateHandle {
            estate_uuid,
            zoom_window_low,
            zoom_window_high,
        })
    }
}
