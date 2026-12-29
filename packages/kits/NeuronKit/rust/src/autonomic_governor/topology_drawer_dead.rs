// autonomic_governor/topology_drawer_dead.rs
//
// The `topology_drawer_dead` function.

use locus_kit::adjectives::State;
use locus_kit::drawer::Drawer;

/// True when the topology treats the drawer as dead: its state is tombstoned
/// or it carries a tombstone stamp. The Swift twin is `Drawer.isTopologyDead`
/// (Drawer+TopologyDead.swift).
pub(super) fn topology_drawer_dead(d: &Drawer) -> bool {
    d.state() == State::Tombstoned || d.tombstoned_at.is_some()
}
