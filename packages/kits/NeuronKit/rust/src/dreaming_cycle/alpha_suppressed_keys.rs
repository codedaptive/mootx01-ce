// dreaming_cycle/alpha_suppressed_keys.rs
//
// The `alpha_suppressed_keys` function.

use std::collections::BTreeSet;
use crate::dreaming_decision::candidate_key;

use super::DreamingSubstrateReader;

/// The candidate keys REM-ALPHA suppresses: every non-retired dreamed tunnel
/// (`dreamed_active_tunnels`) and every non-tombstoned declared drawer-pair
/// tunnel of any lifecycle, retired or not (`existing_tunnel_rows`). The
/// declared rows are GeniusLocusKit's `PairState::Declared` class, the pairs
/// its dreamed-tunnel sink refuses to write.
pub(super) fn alpha_suppressed_keys(reader: &dyn DreamingSubstrateReader) -> BTreeSet<String> {
    let declared = reader
        .existing_tunnel_rows()
        .into_iter()
        .filter(|t| t.tombstoned_at.is_none() && !t.is_dreamed())
        .filter_map(|t| match (&t.source_drawer_id, &t.target_drawer_id) {
            (Some(a), Some(b)) => Some(candidate_key(a, b)),
            _ => None,
        });
    reader
        .dreamed_active_tunnels()
        .iter()
        .map(|t| candidate_key(&t.source_drawer_id, &t.target_drawer_id))
        .chain(declared)
        .collect()
}
