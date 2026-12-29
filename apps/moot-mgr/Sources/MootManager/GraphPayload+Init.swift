// GraphPayload+Init.swift
//
// The GraphPayload initializer: stored per-object nodes and edges into the
// compact parallel-array wire format (MOOT_MGR SPEC §11, GET /api/graph).

import Foundation

extension GraphPayload {
    /// Build a `GraphPayload` from stored per-object nodes and edges.
    ///
    /// Transforms the per-object representation used by the governor's stored
    /// snapshots (`StoredGraphPayload`) into the compact parallel-array wire
    /// format at response-assembly time. Stored data is never re-written.
    ///
    /// Edges whose source or target UUID is not in the node set are dropped.
    /// The snapshot pipeline should not produce such edges; this guard is defensive.
    public init(
        nodes: [GraphNodePayload],
        edges: [GraphEdgePayload],
        communities: [GraphCommunityPayload],
        folds: [GraphFoldPayload] = [],
        bridges: [GraphBridgePayload] = [],
        topologyVersion: Int = 2,
        coordinateFrameVersion: Int = 0,
        viewLevel: String = "full",
        focusKey: String? = nil,
        activityIds: [String] = [],
        activityKeys: [String] = [],
        totalNodeCount: Int? = nil,
        totalEdgeCount: Int? = nil,
        lodTruncated: Bool = false,
        analytics: [GraphAnalyticPayload],
        structurePending: Bool,
        pending: [String],
        generatedTs: String?,
        estate: String,
        snapshotTs: String
    ) {
        // Build node index map and all parallel arrays in one pass.
        var indexMap: [String: Int] = [:]
        indexMap.reserveCapacity(nodes.count)
        var idsArr:         [String]   = []; idsArr.reserveCapacity(nodes.count)
        var communityIdArr: [Int]      = []; communityIdArr.reserveCapacity(nodes.count)
        var centralityArr:  [Double]   = []; centralityArr.reserveCapacity(nodes.count)
        var anomalyArr:     [Bool]     = []; anomalyArr.reserveCapacity(nodes.count)
        var createdTsArr:   [String?]  = []; createdTsArr.reserveCapacity(nodes.count)
        var tombstonedMap:  [String: String] = [:]
        // Code dictionary: deduped, first-seen order. codeToIndex resolves a
        // repeated code to its existing dictionary slot in O(1) instead of
        // re-appending it — this is the mechanism that keeps `codes` sized to
        // the distinct-code count rather than the node count.
        var codesArr:      [String]    = []
        var codeToIndex:   [String: Int] = [:]
        var codeIndexArr:  [Int]       = []; codeIndexArr.reserveCapacity(nodes.count)
        var positionArr: [Int16] = []; positionArr.reserveCapacity(nodes.count * 3)
        var representativeArr: [Int] = []
        let hasCompletePositions = !nodes.isEmpty && nodes.allSatisfy {
            $0.x?.isFinite == true && $0.y?.isFinite == true && $0.z?.isFinite == true
        }
        for (i, n) in nodes.enumerated() {
            indexMap[n.id] = i
            idsArr.append(n.id)
            communityIdArr.append(n.communityId)
            centralityArr.append(n.centrality)
            anomalyArr.append(n.anomaly)
            createdTsArr.append(n.createdTs)
            if let ts = n.tombstonedTs { tombstonedMap["\(i)"] = ts }
            // Absent/empty udcCode → -1 sentinel (no code), never a dictionary entry.
            if let code = n.udcCode, !code.isEmpty {
                if let existing = codeToIndex[code] {
                    codeIndexArr.append(existing)
                } else {
                    let newIndex = codesArr.count
                    codesArr.append(code)
                    codeToIndex[code] = newIndex
                    codeIndexArr.append(newIndex)
                }
            } else {
                codeIndexArr.append(-1)
            }
            func quantize(_ value: Double?) -> Int16 {
                let bounded = min(1.0, max(-1.0, value ?? 0))
                return Int16((bounded * 32_767).rounded())
            }
            if hasCompletePositions {
                positionArr.append(quantize(n.x))
                positionArr.append(quantize(n.y))
                positionArr.append(quantize(n.z))
            }
            if n.representative { representativeArr.append(i) }
        }
        self.ids         = idsArr
        self.communityId = communityIdArr
        self.centrality  = centralityArr
        self.anomaly     = anomalyArr
        self.createdTs   = createdTsArr
        self.tombstoned  = tombstonedMap
        self.codes       = codesArr
        self.codeIndex   = codeIndexArr
        var positionData = Data(capacity: positionArr.count * 2)
        for value in positionArr {
            var littleEndian = value.littleEndian
            withUnsafeBytes(of: &littleEndian) { positionData.append(contentsOf: $0) }
        }
        self.positionQ16 = positionData.base64EncodedString()
        self.representatives = representativeArr

        // One shared origin turns 10-digit epochs into small offsets. This is
        // what keeps truthful 70k-edge replay inside the 5 MB wire ceiling.
        let timeOrigin = edges.flatMap { edge in
            [edge.createdEpochSeconds, edge.tombstonedEpochSeconds].compactMap { $0 }
        }.min()
        self.edgeTimeOrigin = timeOrigin

        // Build compact edges — drop edges whose endpoints are not in the node set.
        var compactEdges: [CompactEdge] = []; compactEdges.reserveCapacity(edges.count)
        for e in edges {
            guard let si = indexMap[e.source], let ti = indexMap[e.target] else { continue }
            compactEdges.append(CompactEdge(
                si: si, ti: ti,
                w: e.weight,
                et: CompactEdge.edgeTypeOrdinal(e.edgeType),
                born: e.createdEpochSeconds.flatMap { t in timeOrigin.map { t - $0 } },
                dead: e.tombstonedEpochSeconds.flatMap { t in timeOrigin.map { t - $0 } }
            ))
        }
        self.edges = compactEdges

        self.communities     = communities
        self.folds           = folds
        self.bridges         = bridges
        self.topologyVersion = topologyVersion
        self.coordinateFrameVersion = coordinateFrameVersion
        self.viewLevel       = viewLevel
        self.focusKey        = focusKey
        self.activityIds     = activityIds
        self.activityKeys    = activityKeys
        self.totalNodeCount  = totalNodeCount ?? nodes.count
        self.totalEdgeCount  = totalEdgeCount ?? edges.count
        self.lodTruncated    = lodTruncated
        self.analytics       = analytics
        self.structurePending = structurePending
        self.pending         = pending
        self.generatedTs     = generatedTs
        self.estate          = estate
        self.snapshotTs      = snapshotTs
    }
}
