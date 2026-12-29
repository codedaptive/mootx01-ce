// topology_analysis/topology_resolution.rs
//
// The `TOPOLOGY_RESOLUTION` constant.

/// Louvain resolution (Reichardt-Bornholdt gamma) for the community lenses.
/// Chosen for the explicit/semantic graph (tunnels + KGFact). Lattice/FDC
/// address overlays are deliberately excluded from Louvain so an address
/// cluster cannot manufacture a fake topology continent.
pub const TOPOLOGY_RESOLUTION: f64 = 0.05;
