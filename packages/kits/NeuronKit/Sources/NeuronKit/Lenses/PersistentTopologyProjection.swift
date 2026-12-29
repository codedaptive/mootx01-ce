// PersistentTopologyProjection.swift
//
// The projection `TopologyProjector.project` (TopologyProjection.swift) returns.

import Foundation

/// Persistable, content-free projection of a topology snapshot into a stable
/// three-level spatial hierarchy. FDC is deliberately absent from every
/// partitioning and coordinate decision; codes are summarized only after the
/// structural projection exists.
struct PersistentTopologyProjection: Sendable {
    struct Node: Sendable {
        let communityKey: String?
        let foldKey: String?
        let x: Double
        let y: Double
        let z: Double
        let representative: Bool
    }

    struct Community: Sendable {
        let rawID: Int
        let stableKey: String
        let size: Int
        let x: Double
        let y: Double
        let z: Double
        let foldCount: Int
        let representativeIDs: [String]
        let classificationPurity: Double
    }

    struct Fold: Sendable {
        let stableKey: String
        let communityKey: String
        let size: Int
        let x: Double
        let y: Double
        let z: Double
        let representativeIDs: [String]
        let dominantUdcCode: String
    }

    struct Bridge: Sendable {
        let level: String
        let sourceKey: String
        let targetKey: String
        let edgeType: String
        let weight: Double
        let edgeCount: Int
    }

    let nodesByID: [String: Node]
    let communities: [Community]
    let folds: [Fold]
    let bridges: [Bridge]
}
