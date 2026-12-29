// InstrumentedTopologyProvider.swift
// InstrumentedTopologyProvider: the test-double GLKNodeTopologyProvider the nodeTreeNative gate tests register.

import Foundation
import Testing
@testable import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory

// MARK: - Test-double provider

/// Instrumented in-memory GLKNodeTopologyProvider for testing.
/// Tracks how many times treeEdges(scope:) has been called so the
/// read-once enforcement test (G1) can assert the call count.
/// `nonisolated(unsafe)` mutable fields are safe here because tests
/// mutate them only before registering the provider (before any
/// concurrent access begins) — sequential test setup, not shared state.
final class InstrumentedTopologyProvider: GLKNodeTopologyProvider {
    /// Parent-map: child → parent.
    private let parentMap: [String: String]
    /// Mutable edge override. When set, replaces parentMap on the SECOND call.
    /// Used to prove that the first-call freeze is honoured (G1).
    /// Set by the test before registering the provider (single-writer, sequential).
    nonisolated(unsafe) var secondCallOverride: [(parent: String, child: String)]? = nil
    /// Call counter for treeEdges(scope:).
    nonisolated(unsafe) private(set) var treeEdgesCallCount: Int = 0

    init(edges: [(parent: String, child: String)]) {
        var map: [String: String] = [:]
        for (parent, child) in edges { map[child] = parent }
        self.parentMap = map
    }

    func parentID(of nodeID: String) async -> String? { parentMap[nodeID] }

    func childIDs(of nodeID: String) async -> [String] {
        parentMap.compactMap { child, parent in parent == nodeID ? child : nil }
    }

    func treeEdges(scope: [String]?) async -> [(parent: String, child: String)] {
        treeEdgesCallCount += 1
        // If this is the second call and there is an override set, return the
        // override to simulate a mutable provider (proves the first-call result
        // was frozen and the second-call mutation is not visible).
        if treeEdgesCallCount > 1, let override = secondCallOverride {
            return override
        }
        let allEdges = parentMap.map { child, parent in (parent: parent, child: child) }
        guard let scope else { return allEdges }
        let scopeSet = Set(scope)
        return allEdges.filter { scopeSet.contains($0.parent) && scopeSet.contains($0.child) }
    }
}
