// Drawer+TopologyDead.swift
//
// The topology snapshot's live rule for one drawer. Rust twin: `topology_drawer_dead`
// (rust/src/autonomic_governor/topology_drawer_dead.rs).

extension Drawer {
    /// A drawer is dead to the topology snapshot when it is tombstoned by state
    /// or carries a tombstone instant; every other drawer is live.
    var isTopologyDead: Bool { state == .tombstoned || tombstonedAt != nil }
}
