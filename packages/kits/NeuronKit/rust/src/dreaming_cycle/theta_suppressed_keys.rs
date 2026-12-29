// dreaming_cycle/theta_suppressed_keys.rs
//
// The `theta_suppressed_keys` function.

use std::collections::BTreeSet;
use locus_kit::tunnel_operational::TunnelLifecycle;
use crate::dreaming_decision::candidate_key;

use super::DreamingSubstrateReader;

/// The candidate keys REM-THETA suppresses, the twin of Swift
/// `runThetaCycle`'s input: every non-retired dreamed tunnel
/// (`dreamed_active_tunnels`) and every active declared drawer-pair tunnel
/// (`existing_tunnel_rows` that are not tombstoned, not dreamed, not retired,
/// in the `Active` lifecycle and have both drawer endpoints).
/// Retired, non-active and tombstoned rows do not suppress, so the
/// association can form again when the evidence returns.
pub(super) fn theta_suppressed_keys(reader: &dyn DreamingSubstrateReader) -> BTreeSet<String> {
    let declared = reader
        .existing_tunnel_rows()
        .into_iter()
        .filter(|t| {
            t.tombstoned_at.is_none()
                && !t.is_dreamed()
                && !t.is_retired()
                && t.lifecycle() == TunnelLifecycle::Active
        })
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
