use crate::drawer::Drawer;
use std::collections::HashSet;

/// Result of `Estate::get_drawers_matching_frame`: the frame-admissible drawers
/// plus the set of ids whose rows physically loaded.
///
/// `loaded_ids` is reported independently of the frame filter so a caller can
/// gate a drop on load success — see `get_drawers_matching_frame`.
#[derive(Debug, Clone)]
pub struct FrameFilteredDrawers {
    /// Drawers from the requested ids that passed the frame's filter chain
    /// (tombstone exclusion always enforced). Ordered per the frame's ordering.
    pub admissible: Vec<Drawer>,
    /// Every id whose row was returned by storage, regardless of frame filter.
    pub loaded_ids: HashSet<String>,
    /// Default-sensitivity exclusions among these physically loaded IDs.
    pub withheld_by_sensitivity: usize,
}
