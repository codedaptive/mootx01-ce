import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit

/// Constellation — the conscious "clusters I never named" recipe (Lens 2,
/// Structure). Reads a wing's drawer-to-drawer tunnel graph and recovers
/// its emergent communities by surfacing NeuronKit's Louvain community
/// detection.
///
/// The recipe entry point is `ConstellationLens`. The result type
/// `Constellation` is the bare NeuronKit type, and the recipe namespace is
/// suffixed so it does not shadow that type.
///
/// Layer discipline (SPEC § 7 B-1/B-2, § 9 I-1/I-2): the recipe only SEQUENCES.
/// It reads the graph via GLK (`recallTunnels`) and clusters via NeuronKit
/// (`constellations`, which surfaces SubstrateML's community detection). It
/// implements no algorithm and reaches no substrate kit directly. No
/// capability gate: this is a structural graph read, not a declared
/// `NeuronKitCapability` reasoning function. Read-only (B-6, I-6).
public enum ConstellationLens {

    /// The community-detection pass budget. Same as SubstrateML's default,
    /// fixed here so the partition is reproducible (C-Det).
    private static let maxPasses = 10

    /// Recover the emergent communities of `wing`'s drawer-to-drawer tunnel
    /// graph. A wing with no tunnels yields no communities. A recall-tunnels
    /// failure propagates.
    ///
    /// - Parameters:
    ///   - now: Caller-supplied timestamp for VizGraph telemetry. Threaded
    ///          down to SubstrateML so analytics rows carry the correct ts.
    ///          Never call Date() inside a kit; the caller provides `now`.
    public static func run(
        kit: GeniusLocusKit,
        handle: EstateHandle,
        wing: String,
        now: Date
    ) async throws -> Constellation {
        try await run(reads: kit, handle: handle, wing: wing, now: now)
    }

    /// Recover communities from the tunnel graph of a wing through the supplied reads.
    static func run(
        reads: some RecipeEstateReads,
        handle: EstateHandle,
        wing: String,
        now: Date
    ) async throws -> Constellation {
        let tunnels = try await reads.recallTunnels(handle, wing: wing, includingRestricted: false)

        // Edges: drawer-to-drawer tunnels only (an absent endpoint is dropped).
        let edges: [(String, String)] = tunnels.compactMap { t in
            guard let a = t.sourceDrawerId, let b = t.targetDrawerId else { return nil }
            return (a, b)
        }

        // A sorted node set gives a stable index assignment.
        var nodeSet = Set<String>()
        for (a, b) in edges {
            nodeSet.insert(a)
            nodeSet.insert(b)
        }
        let nodeIDs = nodeSet.sorted()

        // Pass the estate and `now` so VizGraph analytics carry the estate tag and timestamp.
        return NeuronKit.constellations(nodeIDs: nodeIDs, edges: edges, maxPasses: maxPasses,
                                        estate: handle.estateUUID.uuidString, now: now)
    }
}
