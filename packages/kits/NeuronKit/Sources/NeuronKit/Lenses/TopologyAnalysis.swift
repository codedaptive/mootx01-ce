// Over 150 lines: `NeuronKit.graphTopology` is one function of about 225 lines, and it logs through the file-private `topologyLogger`.

import CoreFoundation
import Foundation
import OSLog
import SubstrateML

// TopologyAnalysis — the estate topology snapshot (VIZ_V2). Surfaces
// SubstrateML's gated Louvain CommunityDetection and EigenvalueCentrality
// over a WEIGHTED graph assembled from drawer/tunnel/KGFact descriptors,
// then shapes the result for the /api/graph wire. Owns no math (I-17);
// pure and total — no estate I/O, no side effects beyond a perf log.
//
// NeuronKit performs analysis: callers (ARIA_MCP) perform the estate reads
// and tombstone-instant resolution, then hand plain descriptors to this function.
//
// Unlike Keystones/Constellation (unit-weight per SPEC § 7.1), topology
// assembles a weighted graph: tunnel 1.0 (explicit structural link),
// kgFact 0.3 (derived shared-subject bond — weaker evidence class),
// lattice 0.2 (derived classification overlay — drawers sharing a real,
// non-"000" udcCode bonded in a star from the earliest-filed member). Lattice
// overlays are emitted on the wire but do not feed centrality or Louvain; the
// default topology clusters on explicit/semantic structure, not storage address.

// Module-scoped logger. Binds NeuronKitLogging.subsystem (default
// "com.mootx01.kit") with category "NeuronKit".
private let topologyLogger = Logger(subsystem: NeuronKitLogging.subsystem, category: "NeuronKit")

// MARK: - Analysis

extension NeuronKit {

    /// Compute the estate topology snapshot from plain descriptors.
    ///
    /// Live/dead partition comes from the descriptors (the caller resolves
    /// store state and tombstone instants). All math — adjacency, Louvain
    /// community detection, eigenvalue centrality, community aggregation —
    /// runs over LIVE entities only. Dead entities appear in the output
    /// (nodes with `communityId: -1`, `centrality: 0.0`; edges with
    /// `tombstonedTs` set) but never in the adjacency, so they cannot shift
    /// community structure.
    ///
    /// The graph is WEIGHTED: tunnel edges 1.0, kgFact shared-subject bonds
    /// 0.3, lattice overlays 0.2. Lattice overlays group live drawers sharing
    /// a real, non-"000" `udcCode` in a star topology — evidence hierarchy:
    /// tunnel (explicit) > kgFact (derived semantic) > lattice (derived classification).
    ///
    /// ADJACENCY SPLIT: eigenvalue centrality and Louvain run on the tunnel+kgFact
    /// adjacency only. Lattice overlays stay visible but cannot mint keystones
    /// or continents by storage address alone.
    ///
    /// Performance: CommunityDetection is O(E·passes), EigenvalueCentrality
    /// O(N log N). Elapsed time above 500ms logs a warning — the signal that
    /// an estate has outgrown compute-on-read and the scheduled-snapshot
    /// path should take over.
    /// - Parameters:
    ///   - estate: Estate UUID string for VizGraph telemetry. Threaded to
    ///             SubstrateML so analytics rows (community.assignment,
    ///             centrality.score) carry the caller's estate tag.
    ///   - now: Caller-supplied timestamp for telemetry. Never read a clock
    ///          inside NeuronKit or SubstrateML; the caller provides `now`.
    public static func graphTopology(drawers: [TopologyDrawerInput],
                                     tunnels: [TopologyTunnelInput],
                                     facts: [TopologyFactInput],
                                     estate: String,
                                     now: Date) -> GraphTopology {
        // Live/dead partition. The descriptor's `tombstoned` flag is the
        // authoritative dead signal (the caller derives it from the state
        // axis and/or the stamp).
        let live = drawers.filter { !$0.tombstoned }
        let dead = drawers.filter { $0.tombstoned }
        let liveTunnels = tunnels.filter { $0.tombstonedAt == nil }
        let deadTunnels = tunnels.filter { $0.tombstonedAt != nil }

        // The math universe is LIVE drawers only: indexOf, adjacency, Louvain,
        // centrality, and communities aggregation all derive from `nodeIDs`.
        let nodeIDs = live.map { $0.id }
        var indexOf = [String: Int](minimumCapacity: nodeIDs.count)
        for (i, id) in nodeIDs.enumerated() { indexOf[id] = i }

        // Undirected WEIGHTED adjacency: [[(neighbor: Int, weight: Double)]].
        // Matches SubstrateML.CommunityDetection / EigenvalueCentrality input.
        var adjacency: [[(neighbor: Int, weight: Double)]] =
            Array(repeating: [], count: nodeIDs.count)

        // Tunnel edges: explicit drawer-to-drawer structural links (weight 1.0).
        for t in liveTunnels {
            guard let srcID = t.sourceDrawerId,
                  let tgtID = t.targetDrawerId,
                  let i = indexOf[srcID],
                  let j = indexOf[tgtID],
                  i != j else { continue }
            adjacency[i].append((neighbor: j, weight: 1.0))
            adjacency[j].append((neighbor: i, weight: 1.0))
        }

        // KGFact edges: group facts by subject; drawers sharing ≥1 identical
        // subject are weakly connected (weight 0.3). O(F) where F = fact count.
        var subjectIndex: [String: [String]] = [:]
        for fact in facts {
            subjectIndex[fact.subject, default: []].append(fact.sourceDrawerID)
        }
        var kgEdges: [GraphTopologyEdge] = []
        for (_, drawerIDs) in subjectIndex where drawerIDs.count > 1 {
            // Sort for determinism (Set iteration order is not stable across
            // runs, so sorted() fixes the edge order).
            var unique = Array(Set(drawerIDs)).sorted()
            // Cap group size to prevent O(n²) edge
            // explosion. Drawers beyond kgFactCliqueCap receive no bond for
            // this subject.
            if unique.count > NeuronKit.kgFactCliqueCap {
                topologyLogger.warning(
                    "NeuronKit.graphTopology: KGFact group has \(unique.count) drawers; capping at \(NeuronKit.kgFactCliqueCap)")
                unique = Array(unique.prefix(NeuronKit.kgFactCliqueCap))
            }
            for i in 0..<unique.count {
                for j in (i + 1)..<unique.count {
                    // createdTs is nil: a shared-subject bond aggregates facts
                    // filed at different instants — no single ingest instant.
                    kgEdges.append(GraphTopologyEdge(
                        source: unique[i], target: unique[j],
                        edgeType: "kgFact", weight: 0.3, createdTs: nil,
                        tombstonedTs: nil))
                    if let ni = indexOf[unique[i]], let nj = indexOf[unique[j]], ni != nj {
                        adjacency[ni].append((neighbor: nj, weight: 0.3))
                        adjacency[nj].append((neighbor: ni, weight: 0.3))
                    }
                }
            }
        }

        // Lattice edges: group live drawers by classified udcCode; for each group ≥2,
        // star-bond from the hub (earliest filedAt; id ascending on tie — deterministic
        // regardless of input permutation). Weight 0.2 — evidence hierarchy:
        // tunnel 1.0 (explicit) > kgFact 0.3 (derived semantic) > lattice 0.2
        // (derived classification). The "000" unclassified sentinel is not a
        // classification and never produces topology force.
        var latticeEdges: [GraphTopologyEdge] = []
        var codeGroups: [String: [TopologyDrawerInput]] = [:]
        for d in live where !d.udcCode.isEmpty && d.udcCode != "000" {
            codeGroups[d.udcCode, default: []].append(d)
        }
        for (_, group) in codeGroups where group.count > 1 {
            // Hub = earliest filedAt; ties broken by id ascending (deterministic
            // across permuted input orders — same snapshot on every call).
            let hub = group.min { a, b in
                if a.filedAt != b.filedAt { return a.filedAt < b.filedAt }
                return a.id < b.id
            }!
            for member in group where member.id != hub.id {
                // createdTs nil: derived bond, no single ingest instant (mirrors kgFact).
                // tombstonedTs nil: derived from live drawers only.
                latticeEdges.append(GraphTopologyEdge(
                    source: hub.id, target: member.id,
                    edgeType: "lattice", weight: 0.2,
                    createdTs: nil, tombstonedTs: nil))
            }
        }

        // ADJACENCY SPLIT — centrality and Louvain both run on tunnel+kgFact.
        // Lattice edges are visual overlays, not default clustering evidence.
        // A lattice star would otherwise create fake keystones and continents by
        // address alone.
        // Latency log only; analytics timestamps use the caller's now.
        let startT = CFAbsoluteTimeGetCurrent()
        // Thread estate and ts from the caller so analytics rows carry the
        // correct estate identifier and timestamp.
        let centralities = SubstrateML.EigenvalueCentrality.compute(
            adjacency: adjacency,
            estate: estate,
            ts: now.timeIntervalSince1970)

        // Full Louvain (phase 1 + aggregation) at the lens resolution over
        // explicit and semantic structure only. Lattice overlays remain visible
        // edges but do not decide community membership.
        // Thread estate and ts from the caller so the community.assignment
        // analytics row carries the correct estate identifier and timestamp.
        let labels = SubstrateML.CommunityDetection.detectFull(
            adjacency: adjacency, maxLevels: topologyMaxLevels,
            maxPasses: topologyMaxPasses, resolution: topologyResolution,
            estate: estate, ts: now.timeIntervalSince1970)
        // Latency log only; this elapsed duration is not an analytics timestamp.
        let elapsed = CFAbsoluteTimeGetCurrent() - startT
        if elapsed > 0.5 {
            topologyLogger.info(
                "graphTopology took \(elapsed, format: .fixed(precision: 2))s for \(nodeIDs.count) nodes — consider the scheduled-snapshot path")
        }

        var communityMap: [String: Int] = [:]
        for (i, label) in labels.enumerated() where i < nodeIDs.count {
            communityMap[nodeIDs[i]] = label
        }

        // Normalize centrality to [0, 1] against the max value.
        let maxC = centralities.max() ?? 1.0
        let norm = maxC > 0 ? maxC : 1.0
        var centralityMap: [String: Double] = [:]
        for (i, c) in centralities.enumerated() where i < nodeIDs.count {
            centralityMap[nodeIDs[i]] = c / norm
        }

        // ISO8601DateFormatter per call is intentional: this is called at
        // low frequency (graph requests and scheduled topology snapshots);
        // the allocation is negligible.
        let iso = ISO8601DateFormatter()
        var nodes = live.map { d in
            GraphTopologyNode(
                id: d.id,
                communityId: communityMap[d.id] ?? 0,
                centrality: centralityMap[d.id] ?? 0.0,
                lastActiveTs: iso.string(from: d.eventTime),
                // Ingest clock, not event semantics: filedAt is when the drawer
                // entered the estate, which is the alive(t) playback boundary.
                createdTs: iso.string(from: d.filedAt),
                tombstonedTs: nil,
                // Empty-string udcCode ("" = unanchored sentinel) normalizes to nil
                // here so downstream consumers never receive an empty classification.
                udcCode: d.udcCode.isEmpty ? nil : d.udcCode,
                sensitivity: d.sensitivity
            )
        }

        // Dead drawers are APPENDED after the live nodes: communityId -1 is
        // the "no community" sentinel and centrality 0.0 reflects that dead
        // entities carry no structural prominence. tombstonedTs may be nil
        // when the caller could not resolve the instant; the -1 sentinel
        // still marks the node dead. udcCode is retained for dead nodes —
        // it is informational and independent of the alive/dead state.
        for d in dead {
            nodes.append(GraphTopologyNode(
                id: d.id,
                communityId: -1,
                centrality: 0.0,
                lastActiveTs: iso.string(from: d.eventTime),
                createdTs: iso.string(from: d.filedAt),
                tombstonedTs: d.tombstonedAt.map { iso.string(from: $0) },
                udcCode: d.udcCode.isEmpty ? nil : d.udcCode,
                sensitivity: d.sensitivity
            ))
        }

        let tunnelEdges: [GraphTopologyEdge] = liveTunnels.compactMap { t in
            guard let src = t.sourceDrawerId, let tgt = t.targetDrawerId else { return nil }
            return .tunnel(t, source: src, target: tgt,
                           createdTs: iso.string(from: t.filedAt), tombstonedTs: nil)
        }
        // Dead tunnels are appended as edges with their real endpoints and the
        // tombstone instant; they were excluded from the adjacency above.
        let deadTunnelEdges: [GraphTopologyEdge] = deadTunnels.compactMap { t in
            guard let src = t.sourceDrawerId, let tgt = t.targetDrawerId else { return nil }
            return .tunnel(t, source: src, target: tgt,
                           createdTs: iso.string(from: t.filedAt),
                           tombstonedTs: t.tombstonedAt.map { iso.string(from: $0) })
        }

        // Count distinct community labels to report the discovered partition.
        let communityCount = Set(labels).count

        // Per-community summaries for constellation labelling: group live
        // drawers by their Louvain label, then pick the dominant UDC code.
        var membersByCommunity: [Int: [TopologyDrawerInput]] = [:]
        for d in live {
            membersByCommunity[communityMap[d.id] ?? 0, default: []].append(d)
        }
        let communities: [GraphTopologyCommunity] = membersByCommunity.map { (id, members) in
            // Most frequent classified udcCode among member drawers. Frequency
            // ties break lexicographically ascending so repeated snapshots of
            // an unchanged estate agree byte-for-byte. "" when all codes are
            // empty or "000" unclassified sentinels.
            var counts: [String: Int] = [:]
            for m in members where !m.udcCode.isEmpty && m.udcCode != "000" {
                counts[m.udcCode, default: 0] += 1
            }
            let dominant = counts.max { a, b in
                a.value != b.value ? a.value < b.value : a.key > b.key
            }?.key ?? ""
            return GraphTopologyCommunity(id: id, size: members.count, dominantUdcCode: dominant)
        }.sorted { a, b in
            a.size != b.size ? a.size > b.size : a.id < b.id
        }

        return GraphTopology(
            nodes: nodes,
            edges: tunnelEdges + kgEdges + latticeEdges + deadTunnelEdges,
            communityCount: communityCount,
            communities: communities
        )
    }
}
