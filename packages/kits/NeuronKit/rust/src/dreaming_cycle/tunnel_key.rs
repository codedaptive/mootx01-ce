// dreaming_cycle/tunnel_key.rs
//
// The `tunnel_key` function.

use crate::dreaming_decision::candidate_key;

use super::TunnelLink;

/// Candidate key for a tunnel, or `None` when it is not drawer-to-drawer.
pub fn tunnel_key(link: &TunnelLink) -> Option<String> {
    match (&link.source_drawer_id, &link.target_drawer_id) {
        (Some(a), Some(b)) => Some(candidate_key(a, b)),
        _ => None,
    }
}
