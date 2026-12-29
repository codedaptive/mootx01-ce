// apply_revisions: marks each unit's replaced_by from the supersedes tunnels and lineage states.

use std::collections::HashMap;

use locus_kit::tunnel::Tunnel;
use locus_kit::tunnel_operational::TunnelKind;

use super::{ComposedRevisionRow, ComposedUnit};

/// Mark explicit revisions: each unit's `replaced_by` becomes the index of a
/// unit that revises it, by either rule:
///
/// 1. an active `supersedes` tunnel whose target is a member of this unit and
///    whose source is a member of another unit (`supersedes` runs from the
///    newer drawer to the one it replaced);
/// 2. a member whose state is superseded (`state_raw` 16) and a member of
///    another unit in the same lineage whose typed state is Cluster A: the
///    unit holding the replacing drawer, when present.
///
/// When several units revise one, the lowest index wins. Tunnels of other
/// kinds are ignored; a unit no rule names keeps `replaced_by` `None` (any
/// value it carried is cleared, so the result depends only on these inputs).
pub fn apply_revisions(
    units: &[ComposedUnit],
    supersedes: &[Tunnel],
    drawers: &[ComposedRevisionRow],
) -> Vec<ComposedUnit> {
    let mut unit_of: HashMap<String, usize> = HashMap::new();
    for (index, unit) in units.iter().enumerate() {
        for member in &unit.members {
            unit_of.entry(member.id.to_lowercase()).or_insert(index);
        }
    }
    let mut replacer: Vec<Option<usize>> = vec![None; units.len()];
    let mut propose = |replaced: usize, replacing: usize| {
        if replaced != replacing {
            replacer[replaced] = Some(replacer[replaced].map_or(replacing, |r| r.min(replacing)));
        }
    };
    for tunnel in supersedes.iter().filter(|t| t.kind == TunnelKind::Supersedes) {
        let source = tunnel.source_drawer_id.as_ref().and_then(|id| unit_of.get(&id.to_lowercase()));
        let target = tunnel.target_drawer_id.as_ref().and_then(|id| unit_of.get(&id.to_lowercase()));
        if let (Some(&s), Some(&t)) = (source, target) {
            propose(t, s);
        }
    }
    let mut living: HashMap<String, Vec<usize>> = HashMap::new();
    for row in drawers.iter().filter(|r| locus_kit::adjectives::State::from_raw(r.state_raw).is_cluster_a()) {
        if let Some(&unit) = unit_of.get(&row.id.to_lowercase()) {
            living.entry(row.lineage.to_lowercase()).or_default().push(unit);
        }
    }
    for row in drawers.iter().filter(|r| locus_kit::adjectives::State::from_raw(r.state_raw) == locus_kit::adjectives::State::Superseded) {
        let Some(&unit) = unit_of.get(&row.id.to_lowercase()) else { continue };
        for &other in living.get(&row.lineage.to_lowercase()).map(Vec::as_slice).unwrap_or(&[]) {
            propose(unit, other);
        }
    }
    units
        .iter()
        .enumerate()
        .map(|(index, unit)| {
            let mut unit = unit.clone();
            unit.replaced_by = replacer[index];
            unit
        })
        .collect()
}
