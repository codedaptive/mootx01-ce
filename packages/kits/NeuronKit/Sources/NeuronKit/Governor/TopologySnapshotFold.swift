// TopologySnapshotFold.swift
//
// One fold of the governor's topology snapshot payload (`TopologySnapshotPayload`).

import Foundation
import GeniusLocusKit
import LatticeLib
import LocusKit
import OSLog
import SubstrateTypes

struct TopologySnapshotFold: Codable, Sendable {
    let stableKey: String
    let communityKey: String
    let size: Int
    let dominantUdcCode: String
    let x: Double
    let y: Double
    let z: Double
    let representativeIds: [String]
}
