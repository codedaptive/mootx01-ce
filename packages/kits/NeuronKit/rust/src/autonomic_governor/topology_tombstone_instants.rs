// autonomic_governor/topology_tombstone_instants.rs
//
// The `topology_tombstone_instants` function.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use genius_locus_kit::{EstateCoordinator, EstateHandle};
use locus_kit::drawer::Drawer;
use substrate_types::RowVerb;

use super::topology_drawer_dead::topology_drawer_dead;

/// Tombstone instants (epoch ms) for the dead drawers that carry no stamp,
/// keyed by drawer id: the Rust twin of Swift's `resolveTombstoneInstant`.
/// Each row reads its own sealed audit trail (GLK `audit_trail`, HLC-ascending)
/// and takes the HLC physical time of its last `tombstone` event; a row with
/// none is absent. The lock is taken per row: each row's read stands alone, so
/// a longer hold buys no consistency, and a per-row hold stays short however
/// many rows are dead. A poisoned lock or a failed read (a non-UUID id
/// included) is logged and gives None, as Swift's throw fails the cadence.
pub(super) fn topology_tombstone_instants(
    coord: &Arc<Mutex<EstateCoordinator>>,
    handle: &EstateHandle,
    estate_id: &str,
    drawers: &[Drawer],
) -> Option<HashMap<String, i64>> {
    let mut instants = HashMap::new();
    for d in drawers.iter().filter(|d| topology_drawer_dead(d) && d.tombstoned_at.is_none()) {
        let trail = coord
            .lock()
            .map_err(|e| format!("coordinator lock poisoned: {e}"))
            .and_then(|c| c.audit_trail(handle, &d.id).map_err(|e| format!("{e:?}")))
            .map_err(|e| eprintln!("AutonomicGovernor: topology audit read failed for estate {estate_id}: {e}"))
            .ok()?;
        if let Some(event) = trail.iter().rev().find(|event| event.verb == RowVerb::Tombstone.token()) {
            instants.insert(d.id.clone(), event.hlc.physical_time);
        }
    }
    Some(instants)
}
