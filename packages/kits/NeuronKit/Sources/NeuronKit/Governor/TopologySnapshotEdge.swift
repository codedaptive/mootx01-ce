// TopologySnapshotEdge.swift
//
// One edge of the governor's topology snapshot payload (`TopologySnapshotPayload`).

import Foundation
import GeniusLocusKit
import LatticeLib
import LocusKit
import OSLog
import SubstrateTypes

/// Graph edge in the governor's topology snapshot payload.
///
/// Tunnel edges carry `kind`, `lifecycle`, `strength`, `contested`, `retired`,
/// `endorsed` and `sensitivity`; kgFact and nmf_bond edges hold nil there, and
/// a nil attribute is ABSENT from the wire (not null).
struct TopologySnapshotEdge: Codable, Sendable {
    let source: String
    let target: String
    let edgeType: String
    let weight: Double
    let decayedWeight: Double
    let createdTs: String?
    let tombstonedTs: String?
    let kind: String?
    let lifecycle: String?
    let strength: String?
    let contested: Bool?
    let retired: Bool?
    let endorsed: Bool?
    let sensitivity: String?

    private enum CodingKeys: String, CodingKey {
        case source, target, edgeType, weight, decayedWeight
        case createdTs, tombstonedTs
        case kind, lifecycle, strength, contested, retired, endorsed, sensitivity
    }

    func encode(to encoder: Encoder) throws {
        var c = encoder.container(keyedBy: CodingKeys.self)
        try c.encode(source, forKey: .source)
        try c.encode(target, forKey: .target)
        try c.encode(edgeType, forKey: .edgeType)
        try c.encode(weight, forKey: .weight)
        try c.encode(decayedWeight, forKey: .decayedWeight)
        try c.encodeIfPresent(createdTs, forKey: .createdTs)
        // tombstonedTs is ALWAYS present: explicit null for live entities (VIZ_V2 contract).
        try c.encode(tombstonedTs, forKey: .tombstonedTs)
        try c.encodeIfPresent(kind, forKey: .kind)
        try c.encodeIfPresent(lifecycle, forKey: .lifecycle)
        try c.encodeIfPresent(strength, forKey: .strength)
        try c.encodeIfPresent(contested, forKey: .contested)
        try c.encodeIfPresent(retired, forKey: .retired)
        try c.encodeIfPresent(endorsed, forKey: .endorsed)
        try c.encodeIfPresent(sensitivity, forKey: .sensitivity)
    }
}
