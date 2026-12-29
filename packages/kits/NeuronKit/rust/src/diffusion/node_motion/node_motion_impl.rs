// node_motion/node_motion_impl.rs
//
// Inherent impl of `NodeMotion`.

use std::collections::HashSet;

use super::NodeMotion;

impl NodeMotion {
    /// The node's current (latest) UDC anchor, or None when none was recorded.
    pub fn current_anchor(&self) -> Option<u64> {
        self.anchor_trajectory.last().copied()
    }

    /// True when the node reanchored — its topic crossed >= 2 distinct codes.
    pub fn reanchored(&self) -> bool {
        let mut seen: HashSet<u64> = HashSet::new();
        for a in &self.anchor_trajectory {
            seen.insert(*a);
        }
        seen.len() > 1
    }
}
