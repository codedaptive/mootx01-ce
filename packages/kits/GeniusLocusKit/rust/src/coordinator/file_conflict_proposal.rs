//! `file_conflict_proposal`: Shared filing step for every tier: decline-matrix check, endpoint
//! resolution (never file fabricated coordinates), capture as Proposed.

use super::*;

/// Shared filing step for every tier: decline-matrix check, endpoint
/// resolution (never file fabricated coordinates), capture as Proposed.
/// Returns the new tunnel id, or `None` when the filing was suppressed
/// or its endpoints could not resolve.
#[allow(clippy::too_many_arguments)]
pub(super) fn file_conflict_proposal(
    coordinator: &EstateCoordinator,
    handle: &EstateHandle,
    node_names: &std::collections::HashMap<String, (String, String)>,
    drawers_by_id: &std::collections::HashMap<&str, &locus_kit::drawer::Drawer>,
    state: &mut ConflictFilingState,
    pair: String,
    a: &str,
    b: &str,
    tier: u8,
    renewal_key: &str,
    label: String,
    now: i64,
) -> Result<Option<String>, VerbDispatchError> {
    use crate::brain::conflict_projection_sweep::decline_matrix_suppresses;
    use locus_kit::frames::TunnelCaptureFrame;
    use locus_kit::tunnel_operational::{TunnelKind, TunnelLifecycle, TunnelOriginClass};

    if state.live_pairs.contains(&pair) {
        state.suppressed += 1;
        return Ok(None);
    }
    if decline_matrix_suppresses(
        tier,
        renewal_key,
        state.withdrawn_by_pair.get(&pair).map(Vec::as_slice).unwrap_or(&[]),
    ) {
        state.suppressed += 1;
        return Ok(None);
    }
    // Endpoint coordinates from the node tree — skip rather than file
    // fabricated coordinates (hunter posture).
    let (Some(da), Some(db)) = (drawers_by_id.get(a), drawers_by_id.get(b)) else {
        return Ok(None);
    };
    let (Some((a_wing, a_room)), Some((b_wing, b_room))) = (
        node_names.get(&da.parent_node_id),
        node_names.get(&db.parent_node_id),
    ) else {
        return Ok(None);
    };
    let mut frame = TunnelCaptureFrame::new(
        a_wing.clone(),
        a_room.clone(),
        b_wing.clone(),
        b_room.clone(),
        label,
        "conflict-projection",
    );
    frame.source_drawer_id = Some(a.to_string());
    frame.target_drawer_id = Some(b.to_string());
    frame.kind = TunnelKind::Contradicts;
    frame.origin_class = TunnelOriginClass::Derived;
    frame.lifecycle = TunnelLifecycle::Proposed;
    let tunnel = coordinator.capture_tunnel(handle, frame, now)?;
    // Filing order is tier 1 → 2 → 3, so inserting here also suppresses
    // same-pair filings at the lower tiers of THIS pass — the claim just
    // went on the books.
    state.live_pairs.insert(pair);
    Ok(Some(tunnel.id))
}
