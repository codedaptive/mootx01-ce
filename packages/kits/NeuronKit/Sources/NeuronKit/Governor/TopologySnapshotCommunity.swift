// TopologySnapshotCommunity.swift
//
// One community of the governor's topology snapshot payload (`TopologySnapshotPayload`).

import Foundation
import GeniusLocusKit
import LatticeLib
import LocusKit
import OSLog
import SubstrateTypes

/// Community summary in the governor's topology snapshot payload.
struct TopologySnapshotCommunity: Codable, Sendable {
    let id: Int
    let size: Int
    let dominantUdcCode: String
    let stableKey: String
    let x: Double
    let y: Double
    let z: Double
    let foldCount: Int
    let representativeIds: [String]
    let classificationPurity: Double
}
