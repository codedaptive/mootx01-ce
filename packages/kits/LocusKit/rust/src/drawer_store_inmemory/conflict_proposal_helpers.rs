//! Conflict-proposal replay, history and decline helpers.
use super::*;

/// Reject rather than clamp: digest-bound evidence must name the stored instant.
pub(super) fn validate_conflict_proposal_timestamp(timestamp: i64) -> Result<(), LocusKitError> {
    use persistence_kit::timestamp::{MIN_ROUND_TRIP_MS, MAX_ROUND_TRIP_MS};
    if !(MIN_ROUND_TRIP_MS..=MAX_ROUND_TRIP_MS).contains(&timestamp) {
        return Err(LocusKitError::InvalidContent(
            "conflict proposal timestamp must be within years 0001-9999".to_owned(),
        ));
    }
    Ok(())
}

pub(super) fn conflict_proposal_pair_key(source: &str, target: &str) -> String {
    let mut ordered = [source.to_lowercase(), target.to_lowercase()];
    ordered.sort();
    format!("{}||{}", ordered[0], ordered[1])
}

/// The rightmost v1 marker is authoritative, even when malformed; it must not
/// fall through to a legacy token elsewhere in the display label.
fn conflict_proposal_replay_identity(label: &str) -> Option<String> {
    if let Some((_, trailer)) = label.rsplit_once(" [locus-proposal:v1;replay=") {
        let encoded = trailer.strip_suffix(']')?;
        if encoded.len() % 2 != 0
            || !encoded.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
        {
            return None;
        }
        return String::from_utf8((0..encoded.len()).step_by(2)
            .map(|index| u8::from_str_radix(&encoded[index..index + 2], 16).ok())
            .collect::<Option<Vec<_>>>()?).ok();
    }
    let (_, token) = label.rsplit_once(' ')?;
    let digest = token.strip_prefix("aria-v2:")?;
    if digest.len() == 64
        && digest.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
    {
        Some(token.to_owned())
    } else {
        None
    }
}

/// Resolve replay, live fallback and decline policy from one ordered pair history.
pub(super) fn conflict_proposal_history_outcome(
    rows: &dyn RowStore,
    request: &crate::drawer_store::AtomicConflictProposalRequest,
) -> Result<Option<crate::drawer_store::AtomicConflictProposalOutcome>, LocusKitError> {
    use crate::drawer_store::AtomicConflictProposalOutcome;

    // A spelling-list predicate cannot find arbitrary mixed-case endpoint history.
    // Read contradictions, then compare the canonical unordered pair in memory.
    let mut tunnels: Vec<Tunnel> = rows.query(T_TUNNELS,
        Some(&StoragePredicate::Eq(Column::new(T_TUNNELS, "kind_id"),
            TypedValue::Int(TunnelKind::Contradicts.raw_value()))),
        &[], None, None,
    ).map_err(LocusKitError::Storage)?.iter().map(tunnel_from_row)
        .filter(|tunnel| tunnel.source_drawer_id.as_deref().zip(tunnel.target_drawer_id.as_deref())
            .is_some_and(|(source, target)| conflict_proposal_pair_key(source, target) == request.pair_key))
        .collect();
    tunnels.sort_by(|a, b| a.filed_at.cmp(&b.filed_at)
        .then_with(|| a.id.as_bytes().cmp(b.id.as_bytes())));
    if let Some(replay) = tunnels.iter().find(|tunnel|
        conflict_proposal_replay_identity(&tunnel.label).as_deref() == Some(request.replay_identity.as_str()))
    {
        if replay.tombstoned_at.is_some()
            || matches!(replay.lifecycle(), TunnelLifecycle::Withdrawn | TunnelLifecycle::Superseded)
        {
            return Ok(Some(AtomicConflictProposalOutcome::Settled));
        }
        return Ok(Some(AtomicConflictProposalOutcome::Existing {
            tunnel_id: replay.id.clone(), lifecycle: conflict_lifecycle_name(replay.lifecycle()).to_owned(),
        }));
    }
    if let Some(existing) = tunnels.iter().find(|tunnel| tunnel.tombstoned_at.is_none()
        && matches!(tunnel.lifecycle(), TunnelLifecycle::Active | TunnelLifecycle::Proposed))
    {
        return Ok(Some(AtomicConflictProposalOutcome::Existing {
            tunnel_id: existing.id.clone(), lifecycle: conflict_lifecycle_name(existing.lifecycle()).to_owned(),
        }));
    }
    let history: Vec<(Option<u8>, String)> = tunnels.iter()
        .filter(|tunnel| matches!(tunnel.lifecycle(), TunnelLifecycle::Withdrawn | TunnelLifecycle::Superseded))
        .map(|tunnel| (conflict_decline_tier(&tunnel.label), tunnel.label.clone()))
        .collect();
    if (request.decline_suppresses)(request.tier, &request.renewal_identity, &history) {
        return Ok(Some(AtomicConflictProposalOutcome::Settled));
    }
    Ok(None)
}

fn conflict_lifecycle_name(lifecycle: TunnelLifecycle) -> &'static str {
    match lifecycle {
        TunnelLifecycle::Active => "active",
        TunnelLifecycle::Proposed => "proposed",
        TunnelLifecycle::Withdrawn => "withdrawn",
        TunnelLifecycle::Superseded => "superseded",
    }
}

fn conflict_decline_tier(label: &str) -> Option<u8> {
    if label.starts_with("dcp: ") {
        Some(1)
    } else if label.starts_with("tier2:") {
        Some(2)
    } else if label.starts_with("tier3:") {
        Some(3)
    } else {
        None
    }
}
