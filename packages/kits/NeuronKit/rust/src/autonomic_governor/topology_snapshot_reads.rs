// autonomic_governor/topology_snapshot_reads.rs
//
// The `topology_snapshot_reads` function.

use std::sync::{Arc, Mutex};
use genius_locus_kit::{EstateCoordinator, EstateHandle};

use super::topology_rows::TopologyRows;

/// Read the topology inputs through the coordinator's verbs. The coordinator
/// lock is held for the four reads only and released on return, before any
/// analysis. A poisoned lock or a failed read is logged and gives None.
pub(super) fn topology_snapshot_reads(
    coord: &Arc<Mutex<EstateCoordinator>>,
    handle: &EstateHandle,
    estate_id: &str,
) -> Option<TopologyRows> {
    let coord = coord
        .lock()
        .map_err(|e| eprintln!("AutonomicGovernor: topology read skipped for estate {estate_id}: coordinator lock poisoned: {e}"))
        .ok()?;
    match (
        coord.all_drawers(handle),
        coord.all_tunnels(handle),
        coord.recall_kg_facts_background(handle),
        coord.estate_node_tree(handle),
    ) {
        (Ok(d), Ok(t), Ok(f), Ok(n)) => Some((d, t, f, n)),
        (d, t, f, n) => {
            for (name, err) in [("drawers", d.err().map(|e| format!("{e:?}"))),
                                ("tunnels", t.err().map(|e| format!("{e:?}"))),
                                ("kg_facts", f.err().map(|e| format!("{e:?}"))),
                                ("node_tree", n.err().map(|e| format!("{e:?}")))] {
                if let Some(e) = err {
                    eprintln!("AutonomicGovernor: topology {name} read failed for estate {estate_id}: {e}");
                }
            }
            None
        }
    }
}
