// TopologySnapshotNode.swift
//
// One node of the governor's topology snapshot payload (`TopologySnapshotPayload`).

import Foundation
import GeniusLocusKit
import LatticeLib
import LocusKit
import OSLog
import SubstrateTypes

// MARK: - Topology snapshot wire-shape types

/// Graph node in the governor's topology snapshot payload.
///
/// Fields match moot-mgr's `GraphNodePayload` so bytes can be decoded at the
/// proxy without field translation. `tombstonedTs` is ALWAYS present on the wire
/// (explicit JSON null for live entities per the VIZ_V2 dissolution contract).
/// `sensitivity` is the drawer's tier read up (`TopologyWireSpelling`), absent
/// when nil. `roomId` and `chestGroupId` place the drawer in the snapshot's
/// rooms and chest groups (`TopologyContainment`) and are absent when it has no
/// such place; `trust`, `state`, `confidence` and `factCount` are always present.
struct TopologySnapshotNode: Codable, Sendable {
    let id: String
    let nounType: Int
    let communityId: Int
    let centrality: Double
    let anomaly: Bool
    let lastActiveTs: String?
    let createdTs: String?
    let tombstonedTs: String?
    /// FDC/UDC classification code of the drawer this node represents.
    /// Nil when the drawer is unanchored. Encoded as ABSENT (not null) when nil,
    /// matching the lastActiveTs/createdTs convention. Older snapshots may omit
    /// it; decoding does not require the key.
    let udcCode: String?
    let sensitivity: String?
    let communityKey: String?
    let foldKey: String?
    let x: Double?
    let y: Double?
    let z: Double?
    let representative: Bool
    let roomId: String?
    let chestGroupId: String?
    let trust: String
    let state: String
    let confidence: String
    /// The loaded KG facts whose source is this drawer.
    let factCount: Int

    private enum CodingKeys: String, CodingKey {
        case id, nounType, communityId, centrality, anomaly
        case lastActiveTs, createdTs, tombstonedTs, udcCode, sensitivity
        case communityKey, foldKey, x, y, z, representative
        case roomId, chestGroupId, trust, state, confidence, factCount
    }

    func encode(to encoder: Encoder) throws {
        var c = encoder.container(keyedBy: CodingKeys.self)
        try c.encode(id, forKey: .id)
        try c.encode(nounType, forKey: .nounType)
        try c.encode(communityId, forKey: .communityId)
        try c.encode(centrality, forKey: .centrality)
        try c.encode(anomaly, forKey: .anomaly)
        try c.encodeIfPresent(lastActiveTs, forKey: .lastActiveTs)
        try c.encodeIfPresent(createdTs, forKey: .createdTs)
        // tombstonedTs is ALWAYS present: explicit null for live entities (VIZ_V2 contract).
        try c.encode(tombstonedTs, forKey: .tombstonedTs)
        // udcCode is ABSENT when nil (not null) — unanchored drawers carry no classification key.
        try c.encodeIfPresent(udcCode, forKey: .udcCode)
        try c.encodeIfPresent(sensitivity, forKey: .sensitivity)
        try c.encodeIfPresent(communityKey, forKey: .communityKey)
        try c.encodeIfPresent(foldKey, forKey: .foldKey)
        try c.encodeIfPresent(x, forKey: .x)
        try c.encodeIfPresent(y, forKey: .y)
        try c.encodeIfPresent(z, forKey: .z)
        try c.encode(representative, forKey: .representative)
        try c.encodeIfPresent(roomId, forKey: .roomId)
        try c.encodeIfPresent(chestGroupId, forKey: .chestGroupId)
        try c.encode(trust, forKey: .trust)
        try c.encode(state, forKey: .state)
        try c.encode(confidence, forKey: .confidence)
        try c.encode(factCount, forKey: .factCount)
    }
}
