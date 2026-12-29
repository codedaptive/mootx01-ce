// GeniusLocusKit+conflictProjectionSweep.swift
//
// The typed lane's orchestration: read the estate once, project KGFacts,
// bucket them on the coordinate index, evaluate every within-bucket pair
// with ConflictEvaluator, and return one deterministic report.
// Retrieval proposes; typed constraints prove — this sweep is the proving
// half that the lexical hunter (GeniusLocusKit+huntContradictions.swift) cannot supply.
//
// The sweep is a pure read: no clock (all instants come from stored fact
// and drawer times), no writes, no tunnel proposals. Downstream surfaces
// (moot_hunt_contradictions / moot_dream report sections) render the
// findings; tunnel lifecycle wiring lives in GeniusLocusKit+proposeConflictTunnels.swift.

import Foundation
import LocusKit
import SubstrateML

public extension GeniusLocusKit {

    /// Run one typed conflict-projection sweep over `handle` (M0 §7's
    /// proving lane). Pure read — proposes no tunnels, mutates nothing.
    func conflictProjectionSweep(
        in handle: EstateHandle,
        registry: ConflictRuleRegistry = .v01,
        bucketCap: Int = ConflictCoordinateIndex.defaultBucketCap
    ) async throws -> ConflictProjectionSweepReport {
        let estate = try estate(for: handle)
        let facts = try await estate.allKGFacts()

        // One hydration for both per-drawer inputs: validity instants
        // and sensitivity ceilings.
        let sourceDrawerIDs = Array(Set(facts.map(\.sourceDrawerID)))
        var eventTimeSeconds: [String: Int64] = [:]
        var sensitivityRaw: [String: Int] = [:]
        if !sourceDrawerIDs.isEmpty {
            for drawer in try await estate.hydrateBodies(ids: sourceDrawerIDs) {
                eventTimeSeconds[drawer.id] =
                    Int64(drawer.eventTime.timeIntervalSince1970.rounded(.down))
                sensitivityRaw[drawer.id] = drawer.adjectiveSensitivity.rawValue
            }
        }

        // Accepted supersession: an ACTIVE supersedes tunnel between the
        // two source drawers (review-accept sets lifecycle .active).
        var acceptedPairs: Set<String> = []
        for tunnel in try await estate.allTunnels()
        where tunnel.kind == .supersedes && tunnel.lifecycle == .active {
            if let s = tunnel.sourceDrawerId, let t = tunnel.targetDrawerId {
                acceptedPairs.insert(Self.pairKey(s, t))
            }
        }

        return ConflictSweepCore.run(
            facts: facts,
            eventTimeSecondsBySourceDrawer: eventTimeSeconds,
            sensitivityRawBySourceDrawer: sensitivityRaw,
            acceptedSupersessionPairs: acceptedPairs,
            registry: registry,
            bucketCap: bucketCap)
    }
}
