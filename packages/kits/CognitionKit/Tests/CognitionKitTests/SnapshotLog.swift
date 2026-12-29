// SnapshotLog.swift
//
// GLKRecallRecorder's log of one snapshot, filled by a fake whose reads
// forward 1:1 to GLK.

import Foundation
import Synchronization
@testable import GeniusLocusKit
import LocusKit
import NeuronKit
@testable import CognitionKit
import CognitionKitTestSupport

/// One snapshot under construction, filled by the forwarding fake's scripts.
final class SnapshotLog: Sendable {
    let state: Mutex<GLKRecallRecording.Snapshot>
    /// Requests seen twice whose recorded hits differed (GLK nondeterminism).
    let conflicts = Mutex<[String]>([])

    init(_ snapshot: GLKRecallRecording.Snapshot) { state = Mutex(snapshot) }

    func record(_ request: GLKRecallRequest, _ result: GLKRecallResult) throws {
        let recall = GLKRecallRecording.Recall(
            request: .init(request),
            hits: result.hits.map {
                .init(id: $0.id, drawer: $0.drawer, sources: $0.sources.sorted { $0.rawValue < $1.rawValue },
                      score: .init($0.score))
            },
            anchorUDC: result.queryLatticeAnchor?.udcCode, anchorQID: result.queryLatticeAnchor?.qid)
        let encoded = try GLKRecallRecording.encoder().encode(recall.hits)
        let earlier = state.withLock { s in s.recalls.first { $0.request == recall.request } }
        guard let earlier else {
            state.withLock { $0.recalls.append(recall) }
            return
        }
        if try GLKRecallRecording.encoder().encode(earlier.hits) != encoded {
            conflicts.withLock { $0.append("\(recall.request)") }
        }
    }

    func forwardingReads(kit: GeniusLocusKit) async throws -> RecipeEstateReadsFake {
        let reads = RecipeEstateReadsFake()
        let now = try RecordingPlan.now(snapshot: state.withLock { $0.name })
        await reads.scriptRecallRequest { [self] handle, request in
            let result = try await kit.recall(handle, request, now: now)
            try record(request, result)
            return result
        }
        await reads.scriptProvisionedRecallTuning { [self] handle in
            let tuning = try await kit.provisionedRecallTuning(for: handle)
            state.withLock { $0.tuning = tuning }
            return tuning
        }
        await reads.scriptResolveNodeNames { [self] handle, ids in
            let names = try await kit.resolveNodeNames(handle, parentNodeIds: ids)
            state.withLock { s in
                if !s.nodeNames.contains(where: { $0.parentNodeIds == ids }) {
                    s.nodeNames.append(.init(
                        parentNodeIds: ids,
                        names: names.mapValues { .init(wing: $0.wing, room: $0.room) }))
                }
            }
            return names
        }
        await reads.scriptHydrate { [self] handle, ids in
            let bodies = try await kit.hydrate(handle, ids: ids)
            state.withLock { s in
                s.hydrated.merge(bodies) { _, new in new }
                s.hydrateRequested = Array(Set(s.hydrateRequested).union(ids)).sorted()
            }
            return bodies
        }
        return reads
    }
}
