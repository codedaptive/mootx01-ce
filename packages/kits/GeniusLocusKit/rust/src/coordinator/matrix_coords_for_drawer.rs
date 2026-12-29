//! `EstateCoordinator::matrix_coords_for_drawer`: Derive `MatrixValueCoord` set from a `Drawer`'s
//! three bitmap fields.

use super::*;

impl EstateCoordinator {
    /// Derive `MatrixValueCoord` set from a `Drawer`'s three bitmap fields.
    ///
    /// Uses the fieldPath/value pairs the AuditBridge writes to the UnifiedAuditLog when
    /// a drawer is captured: "adjective", "operational", and "provenance".
    /// Zero-bitmap fields are excluded because MatrixTier.apply_capture skips
    /// zero-bitmap coords — a zero-bitmap field never appears as a key in the O
    /// or T matrices, so including it would always produce a cache miss and
    /// contribute 0.0 to the score.
    pub(super) fn matrix_coords_for_drawer(drawer: &Drawer) -> Vec<crate::matrix::MatrixValueCoord> {
        use crate::audit::UnifiedAuditValue;
        use crate::matrix::MatrixValueCoord;
        let mut coords = Vec::new();
        if drawer.adjective_bitmap != 0 {
            coords.push(MatrixValueCoord::new(
                "adjective",
                UnifiedAuditValue::Bitmap(drawer.adjective_bitmap as u64),
            ));
        }
        if drawer.operational_bitmap != 0 {
            coords.push(MatrixValueCoord::new(
                "operational",
                UnifiedAuditValue::Bitmap(drawer.operational_bitmap as u64),
            ));
        }
        if drawer.provenance != 0 {
            coords.push(MatrixValueCoord::new(
                "provenance",
                UnifiedAuditValue::Bitmap(drawer.provenance as u64),
            ));
        }
        coords
    }
}
