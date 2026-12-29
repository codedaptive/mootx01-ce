// autonomic_governor/topology_drawer_inputs.rs
//
// The `topology_drawer_inputs` function.

use std::collections::HashMap;

use locus_kit::drawer::Drawer;

use crate::topology_analysis::TopologyDrawerInput;
use super::topology_drawer_dead::topology_drawer_dead;
use super::topology_drawer_sensitivity::topology_drawer_sensitivity;

/// Map drawers to the analysis descriptors. A dead drawer's instant is its
/// stamp, else the audit fallback from `instants`; a live drawer has none, as
/// Swift's `tombstonedAt: dead ? try await resolveTombstoneInstant(d) : nil`.
pub(super) fn topology_drawer_inputs(
    drawers: &[Drawer],
    instants: &HashMap<String, i64>,
) -> Vec<TopologyDrawerInput> {
    drawers.iter()
        .map(|d| {
            let dead = topology_drawer_dead(d);
            TopologyDrawerInput {
                id: d.id.clone(),
                udc_code: d.udc_code.clone(),
                filed_at: d.filed_at,
                event_time: d.event_time,
                tombstoned: dead,
                tombstoned_at: if dead { d.tombstoned_at.or_else(|| instants.get(&d.id).copied()) } else { None },
                sensitivity: Some(topology_drawer_sensitivity(d).to_owned()),
            }
        })
        .collect()
}
