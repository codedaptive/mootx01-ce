// GraphPayload+Encoding.swift
//
// GraphPayload's custom encode: parallel node arrays, compact edges and
// explicit JSON nulls (MOOT_MGR SPEC §11, GET /api/graph).

import Foundation

extension GraphPayload {
    // MARK: - Encoding

    private enum CodingKeys: String, CodingKey {
        case ids, communityId, centrality, anomaly, createdTs, tombstoned, edges, edgeTimeOrigin
        case codes, codeIndex
        case positionQ16, representatives
        case communities, folds, bridges, topologyVersion, coordinateFrameVersion, viewLevel, focusKey
        case activityIds, activityKeys
        case totalNodeCount, totalEdgeCount, lodTruncated
        case analytics, structurePending, pending, generatedTs, estate, snapshotTs
    }

    /// Custom encode — parallel node arrays + compact edges + `generatedTs` as explicit null.
    public func encode(to encoder: Encoder) throws {
        var c = encoder.container(keyedBy: CodingKeys.self)
        // Parallel node arrays (compact layout).
        try c.encode(ids,         forKey: .ids)
        try c.encode(communityId, forKey: .communityId)
        try c.encode(centrality,  forKey: .centrality)
        try c.encode(anomaly,     forKey: .anomaly)
        // createdTs: encodes nil entries as explicit JSON nulls (wire contract).
        var createdTsC = c.nestedUnkeyedContainer(forKey: .createdTs)
        for ts in createdTs { try createdTsC.encode(ts) }  // nil encodes as null
        try c.encode(tombstoned,  forKey: .tombstoned)
        // Dictionary-encoded per-node classification codes. Always
        // present — `[]`/`[]` on the local-fallback path (no nodes), never null.
        try c.encode(codes,      forKey: .codes)
        try c.encode(codeIndex,  forKey: .codeIndex)
        try c.encode(positionQ16, forKey: .positionQ16)
        try c.encode(representatives, forKey: .representatives)
        // Compact edges: four-field structural prefix plus factual explicit-edge
        // epoch seconds when available. See CompactEdge.encode(to:).
        try c.encode(edges,       forKey: .edges)
        try c.encode(edgeTimeOrigin, forKey: .edgeTimeOrigin)
        // Unchanged envelope fields.
        try c.encode(communities,      forKey: .communities)
        try c.encode(folds,            forKey: .folds)
        try c.encode(bridges,          forKey: .bridges)
        try c.encode(topologyVersion,  forKey: .topologyVersion)
        try c.encode(coordinateFrameVersion, forKey: .coordinateFrameVersion)
        try c.encode(viewLevel,        forKey: .viewLevel)
        try c.encode(focusKey,         forKey: .focusKey)
        try c.encode(activityIds,      forKey: .activityIds)
        try c.encode(activityKeys,     forKey: .activityKeys)
        try c.encode(totalNodeCount,   forKey: .totalNodeCount)
        try c.encode(totalEdgeCount,   forKey: .totalEdgeCount)
        try c.encode(lodTruncated,     forKey: .lodTruncated)
        try c.encode(analytics,        forKey: .analytics)
        try c.encode(structurePending, forKey: .structurePending)
        try c.encode(pending,          forKey: .pending)
        try c.encode(generatedTs,      forKey: .generatedTs)  // nil → explicit null
        try c.encode(estate,           forKey: .estate)
        try c.encode(snapshotTs,       forKey: .snapshotTs)
    }
}
