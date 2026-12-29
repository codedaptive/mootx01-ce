// Over 150 lines: recallTunnels(_:_:) is one declaration plus the file's required header; splitting its body would be a logic change.
import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import CryptoKit
import CorpusKit
import EngramLib
import FactExtractionKit
import LocusKit
import PersistenceKit
import SynapseKit
import SubstrateTypes

public extension GeniusLocusKit {
    // MARK: - recallTunnels

    /// Recall the tunnels originating in `wing` from the estate addressed
    /// by `handle`, unioned with any host-tree containment edges from a
    /// registered `GLKNodeTopologyProvider`.
    ///
    /// Resolves the handle through `estate(for:)` and returns the
    /// non-tombstoned drawer-to-drawer tunnels whose source is `wing`,
    /// in stable filed-at order. These edges are the graph the structural
    /// reasoning-lens recipes (keystones, constellation, free association,
    /// tunnel successor) read; the recipe layer never reaches the substrate
    /// directly. Read-only; a wing with no tunnels reads empty.
    ///
    /// G1 — read-once-and-freeze: when a `GLKNodeTopologyProvider` is registered
    /// for `handle`, `provider.treeEdges(scope: nil)` is called EXACTLY ONCE
    /// at the top of this method. The result is frozen into a local constant
    /// before the estate tunnel read begins. No subsequent provider call is
    /// made during this method or any downstream computation that consumes
    /// the returned array. The deterministic recall/lens path sees only the
    /// frozen snapshot.
    ///
    /// G4 — topology boundary: the provider supplies ONLY edge topology
    /// (parent/child id pairs). No node content crosses this boundary.
    ///
    /// G5 — wing-scoped privacy boundary:
    /// after treeEdges returns the full estate forest, this method filters to
    /// only edges whose child is, by position in the estate's node tree, a
    /// room of the queried `wing` or a chest under one. Without this filter,
    /// foreign-wing room nodes would be injected as synthetic tunnels falsely
    /// labelled with `wing`, leaking topology across wing boundaries.
    /// Root→wing-node edges are excluded by tree position (the root and the
    /// wing nodes are never rooms or chests), whatever the display names.
    ///
    /// B-1 — layer discipline: the structural lenses (CognitionKit) call
    /// this method and receive the unioned edge set. They never import or
    /// reference `GLKNodeTopologyProvider` directly.
    ///
    /// When no provider is registered, the method returns only stored tunnels.
    ///
    /// `includingRestricted` forwards to the LocusKit tunnel sensitivity
    /// gate's one sanctioned widening: the vault export's private-scope
    /// opt-in. Default keeps the no-claims Normal-tier ceiling; secret-tier
    /// edges are excluded unconditionally either way.
    ///
    /// - Throws: `GeniusLocusKitError.estateNotOpen` if `handle` is stale.
    func recallTunnels(
        _ handle: EstateHandle, wing: String,
        includingRestricted: Bool = false
    ) async throws -> [Tunnel] {
        let estate = try estate(for: handle)

        // G1 — read-once-and-freeze. Call treeEdges exactly once here;
        // no provider method is called again during this recall or by any
        // consumer of the returned array.
        //
        // G5 — wing-scoped privacy: the raw treeEdges result covers the
        // FULL estate forest (all wings, all rooms), and the provider is host
        // supplied, so its edges are filtered, never trusted for shape. An
        // edge is kept only when its child is, by position in the estate's own
        // node tree, a room of `wing` or a chest under such a room. Root→wing
        // edges drop out because neither the root nor a wing node is ever in
        // that set; no child is compared by name. Ids that are not nodes of
        // this estate drop out too. These are NodeStore reads, NOT a second
        // treeEdges call; G1 is fully satisfied.
        let frozenTreeEdges: [(parent: String, child: String)]
        if let provider = nodeTopologyProviders[handle] {
            let allEdges = await provider.treeEdges(scope: nil)
            if allEdges.isEmpty {
                frozenTreeEdges = []
            } else {
                let members = try await Self.wingContainerNodeIds(
                    in: estate.nodeStore, wing: wing)
                // Child ids parse as UUIDs, so either spelling matches.
                frozenTreeEdges = allEdges.filter { edge in
                    UUID(uuidString: edge.child).map { members.contains($0) } ?? false
                }
            }
        } else {
            // No provider registered: empty tree edge set. Structural lenses see
            // only stored tunnel edges.
            frozenTreeEdges = []
        }

        // Read stored tunnels from the estate.
        let storedTunnels = try await estate.tunnelsFromWing(
            wing, includingRestricted: includingRestricted)

        // No tree edges: return the stored tunnels unchanged.
        guard !frozenTreeEdges.isEmpty else {
            return storedTunnels
        }

        // Union: append synthetic containment tunnels from the frozen tree snapshot.
        // Each tree edge (parent, child) becomes a Tunnel with:
        //   - label: "containment" — the tag a lens uses to weight tree-vs-graph edges
        //   - kind: .references — the closest existing TunnelKind vocabulary entry;
        //     TunnelKind does not have a dedicated `containment` case (LocusKit is
        //     immutable from this layer), so the label is the discriminator.
        //   - sourceDrawerId / targetDrawerId: the node ids (parent → child direction)
        //   - filedAt: .distantPast — synthetic tunnels have no real filing time;
        //     .distantPast keeps them stable-sortable below real tunnels
        //   - addedBy: "nodeTopologyProvider" — provenance marker
        // All bitmap fields are 0 (default active/normal state).
        let synthetic: [Tunnel] = frozenTreeEdges.map { edge in
            Tunnel(
                id: "containment:\(edge.parent):\(edge.child)",
                sourceWing: wing,
                sourceRoom: "topology",
                sourceDrawerId: edge.parent,
                targetWing: wing,
                targetRoom: "topology",
                targetDrawerId: edge.child,
                label: "containment",
                kind: .references,
                adjectiveBitmap: 0,
                operationalBitmap: 0,
                provenanceBitmap: 0,
                addedBy: "nodeTopologyProvider",
                filedAt: .distantPast
            )
        }

        return storedTunnels + synthetic
    }
}
