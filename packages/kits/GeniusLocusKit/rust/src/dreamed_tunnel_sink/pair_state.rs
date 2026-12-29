//! How a candidate pair stands in the estate's tunnels, for the dream sink's
//! `write_dreamed_tunnels`.

use locus_kit::tunnel::Tunnel;

/// True when `tunnel` joins the two drawers, in either direction.
fn joins(tunnel: &Tunnel, a: &str, b: &str) -> bool {
    let source = tunnel.source_drawer_id.as_deref();
    let target = tunnel.target_drawer_id.as_deref();
    (source == Some(a) && target == Some(b)) || (source == Some(b) && target == Some(a))
}

/// The pair's tunnel of interest, chosen in this order: a declared tunnel
/// (it blocks every write), a dreamed tunnel that is not retired (the pair is
/// already linked), then a retired dreamed tunnel (the revival target). Within
/// a class the earliest `filed_at`, then the smallest id, wins, so the choice
/// does not depend on store order.
pub(super) enum PairState {
    Declared(String),
    DreamedLive(String),
    DreamedRetired(String),
    Unlinked,
}

pub(super) fn pair_state(tunnels: &[Tunnel], a: &str, b: &str) -> PairState {
    let mut pair: Vec<&Tunnel> = tunnels
        .iter()
        .filter(|t| t.tombstoned_at.is_none() && joins(t, a, b))
        .collect();
    pair.sort_by(|x, y| x.filed_at.cmp(&y.filed_at).then_with(|| x.id.cmp(&y.id)));
    if let Some(t) = pair.iter().find(|t| !t.is_dreamed()) {
        return PairState::Declared(t.id.clone());
    }
    if let Some(t) = pair.iter().find(|t| !t.is_retired()) {
        return PairState::DreamedLive(t.id.clone());
    }
    match pair.first() {
        Some(t) => PairState::DreamedRetired(t.id.clone()),
        None => PairState::Unlinked,
    }
}
