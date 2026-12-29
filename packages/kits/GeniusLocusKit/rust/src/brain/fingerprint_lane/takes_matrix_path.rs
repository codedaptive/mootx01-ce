// brain/fingerprint_lane/takes_matrix_path.rs — whether an item takes the
// matrix path or the short-item probe construction.

use super::MIN_INTRA_ITEM_UNITS;

/// Whether an item with `unit_count` reduction units (sentences) takes the
/// matrix path (true) or the short-item probe construction (false).
pub fn takes_matrix_path(unit_count: usize) -> bool {
    unit_count >= MIN_INTRA_ITEM_UNITS
}
