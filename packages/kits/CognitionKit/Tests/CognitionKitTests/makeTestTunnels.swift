// makeTestTunnels.swift
//
// Test tunnels, one `.references` tunnel per (source, target) drawer-id edge.

import Foundation
@testable import GeniusLocusKit
import LocusKit
@testable import CognitionKit

func makeTestTunnels(_ edges: [(String, String)], wing: String, label: String = "relates") -> [Tunnel] {
    edges.enumerated().map { index, edge in
        Tunnel(
            id: "tunnel-\(index)", sourceWing: wing, sourceRoom: "r", sourceDrawerId: edge.0,
            targetWing: wing, targetRoom: "r", targetDrawerId: edge.1, label: label,
            kind: .references, addedBy: "user",
            filedAt: Date(timeIntervalSince1970: 1_800_000_000 + Double(index)))
    }
}
