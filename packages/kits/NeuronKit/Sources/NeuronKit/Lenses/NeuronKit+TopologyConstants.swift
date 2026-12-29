// NeuronKit+TopologyConstants.swift
//
// The Louvain and clique bounds `NeuronKit.graphTopology` (TopologyAnalysis.swift) runs with.

import CoreFoundation
import Foundation
import OSLog
import SubstrateML

extension NeuronKit {
    /// Louvain passes per level for the topology snapshot. Higher than the
    /// lens default (10) because the dashboard graph is read far less often
    /// than the lens surfaces and benefits from the extra convergence on larger estates.
    public static let topologyMaxPasses = 20

    /// Maximum phase-2 aggregation levels for full Louvain. Typical
    /// convergence is 2–4 levels; 10 is generous headroom that still bounds
    /// the worst case.
    public static let topologyMaxLevels = 10

    /// Louvain resolution (Reichardt-Bornholdt gamma) for the community
    /// lenses. Chosen for the explicit/semantic graph (tunnels + KGFact).
    /// Lattice/FDC address overlays are deliberately excluded from Louvain so
    /// an address cluster cannot manufacture a fake topology continent.
    public static let topologyResolution = 0.05

    /// Maximum number of drawers per KGFact subject group bonded into the
    /// shared-subject clique. A subject shared by many
    /// drawers (generic label or data-quality issue) generates O(n²) adjacency
    /// edges; capping at kgFactCliqueCap limits one group to at most
    /// kgFactCliqueCap*(kgFactCliqueCap-1)/2 = 1 225 edges. Drawers beyond
    /// the cap are excluded from bonding for that subject — they still appear
    /// in the graph as isolated or tunnel-bonded nodes. Cap hit is logged once
    /// per group at warning level (no subject content — avoids leaking user data).
    public static let kgFactCliqueCap = 50
}
