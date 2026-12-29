// autonomic_governor/topology_rows.rs
//
// The `TopologyRows` type alias.

/// The topology inputs: every drawer and tunnel row (tombstoned included),
/// the active facts, and GLK's wing/room/chest tree.
pub(super) type TopologyRows = (
    Vec<locus_kit::drawer::Drawer>,
    Vec<locus_kit::tunnel::Tunnel>,
    Vec<locus_kit::kg_fact::KGFact>,
    genius_locus_kit::coordinator::EstateNodeTree,
);
