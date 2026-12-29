// GLKRecallRecording+Snapshot.swift
//
// A recorded snapshot replayed through a RecipeEstateReadsFake.

import Foundation
@testable import GeniusLocusKit
import LocusKit
import NeuronKit
@testable import CognitionKit
import CognitionKitTestSupport

extension GLKRecallRecording.Snapshot {
    /// A fake that answers this snapshot's recorded reads and throws
    /// `FakeUnscripted` on any other.
    func makeReads() async -> RecipeEstateReadsFake {
        let reads = RecipeEstateReadsFake()
        let snapshot = self
        await reads.scriptRecallRequest { _, request in
            let key = GLKRecallRecording.RequestKey(request)
            guard let recall = snapshot.recalls.first(where: { $0.request == key }) else {
                throw FakeUnscripted(verb: "recall(request) \(key)")
            }
            return recall.result(for: request)
        }
        if let tuning {
            await reads.scriptProvisionedRecallTuning { _ in tuning }
        }
        await reads.scriptResolveNodeNames { _, ids in
            guard let call = snapshot.nodeNames.first(where: { $0.parentNodeIds == ids }) else {
                throw FakeUnscripted(verb: "resolveNodeNames \(ids)")
            }
            return call.names.mapValues { (wing: $0.wing, room: $0.room) }
        }
        let requested = Set(hydrateRequested)
        await reads.scriptHydrate { _, ids in
            var bodies: [String: String] = [:]
            for id in ids {
                guard requested.contains(id) else { throw FakeUnscripted(verb: "hydrate \(id)") }
                bodies[id] = snapshot.hydrated[id]
            }
            return bodies
        }
        return reads
    }
}
