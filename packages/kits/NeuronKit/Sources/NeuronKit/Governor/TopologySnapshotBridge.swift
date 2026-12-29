// TopologySnapshotBridge.swift
//
// One bridge of the governor's topology snapshot payload (`TopologySnapshotPayload`).

import Foundation
import GeniusLocusKit
import LatticeLib
import LocusKit
import OSLog
import SubstrateTypes

struct TopologySnapshotBridge: Codable, Sendable {
    let level: String
    let sourceKey: String
    let targetKey: String
    let edgeType: String
    let weight: Double
    let edgeCount: Int
}
