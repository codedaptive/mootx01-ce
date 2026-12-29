// ShadowReclaimGuardProviderTests fixtures shared by the split files of the suite declared in ShadowReclaimGuardProviderTests.swift.

import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
@testable import SynapseKit
import CorpusKitProviders
import Testing
@testable import CorpusKit
import CorpusKitTestSupport

extension ShadowReclaimGuardProviderTests {
    /// Process 1: publishes generation 1 for `model` (S = 1), then leaves an orphan for
    /// it at G = 2. When `staleReferenceID` is set, also writes a counts reference under
    /// `<model>@G` for that item, the stale reference row a crashed wing build leaves.
    /// Returns G.
    func stageOrphan(
        _ estate: ShadowGuardEstate, model: String, staleReferenceID: String? = nil
    ) async throws -> Int64 {
        let storage = try await shadowGuardOpenProviderEstate(estate)
        let vectors = VectorStore(storage: storage)
        let published = try await shadowGuardPublishEmpty(vectors, modelID: model)
        #expect(published == 1, "precondition: the first publish is generation 1; got \(published)")
        let orphan = try await shadowGuardLeaveOrphan(vectors, modelID: model, now: Self.providerNow)
        if let staleReferenceID {
            try await CorpusProviderCountsStore(storage: storage).upsertReference(
                .init(modelID: "\(model)@\(orphan)", modelVersion: "1.1.0",
                      contentID: staleReferenceID, revision: 1, digest: "stale-digest",
                      updatedAt: Self.providerNow),
                into: storage.rowStore)
        }
        await storage.close()
        return orphan
    }

    /// Process 1 for the estate reclaim: publishes `model` generation 1, writes the
    /// lsa-v1 basis row the reclaim guard looks for, and leaves an orphan for it. Returns G.
    func stageEstateLSAOrphan(_ estate: ShadowGuardEstate, model: String) async throws -> Int64 {
        let storage = try await shadowGuardOpenProviderEstate(estate)
        let vectors = VectorStore(storage: storage)
        try await shadowGuardPublishEmpty(vectors, modelID: model)
        try await BasisStore(storage: storage).upsert(.init(
            modelID: model, modelVersion: "1.1.0", basis: Data("lsa-v1-seed".utf8),
            trainedAt: Self.providerNow, trainedChunkCount: 3))
        let orphan = try await shadowGuardLeaveOrphan(vectors, modelID: model, now: Self.providerNow)
        await storage.close()
        return orphan
    }

    /// Fixed clock for every provider call. The providers take `now` as a parameter.
    static let providerNow = Date(timeIntervalSinceReferenceDate: 26_000_000)

    /// Five documents across three overlapping topics, enough vocabulary for a rank-limited
    /// LSA fit. The IDs and digests are fixed so the reference rows are predictable.
    static let wingDocuments: [ScopedLSADocument] = [
        .init(id: "wing-doc-1", revision: 1, digest: "wing-digest-1",
              text: "copper wire conducts electricity through the coil"),
        .init(id: "wing-doc-2", revision: 1, digest: "wing-digest-2",
              text: "steel beams support the bridge deck under heavy load"),
        .init(id: "wing-doc-3", revision: 1, digest: "wing-digest-3",
              text: "river sediment carries nutrients into the delta"),
        .init(id: "wing-doc-4", revision: 1, digest: "wing-digest-4",
              text: "electric motor coil winding uses copper insulation"),
        .init(id: "wing-doc-5", revision: 1, digest: "wing-digest-5",
              text: "bridge cables carry steel tension across the river"),
    ]

    /// Four room members in two chests. The room builder rejects an ID repeated in the
    /// cohort, an empty chest or digest, and any state or sensitivity outside its
    /// admitted values, so these members use state 0 and sensitivity 0.
    static let roomDocuments: [RoomTopicDocument] = [
        .init(id: "room-doc-1", chestID: "chest-a", revision: 1, digest: "room-digest-1",
              text: "copper wire conducts electricity through the coil", rawState: 0, rawSensitivity: 0),
        .init(id: "room-doc-2", chestID: "chest-a", revision: 1, digest: "room-digest-2",
              text: "electric motor coil winding uses copper insulation", rawState: 0, rawSensitivity: 0),
        .init(id: "room-doc-3", chestID: "chest-b", revision: 1, digest: "room-digest-3",
              text: "steel beams support the bridge deck under heavy load", rawState: 0, rawSensitivity: 0),
        .init(id: "room-doc-4", chestID: "chest-b", revision: 1, digest: "room-digest-4",
              text: "bridge cables carry steel tension across the river", rawState: 0, rawSensitivity: 0),
    ]

    /// Rank 2 keeps the NMF fit small for four documents. The minimum of three sources is
    /// the builder's floor, and the tests state it explicitly.
    static let roomOptions = RoomTopicBuildOptions(
        rank: 2, maxIterations: 50, seed: 7, minimumSources: 3)

    /// The error T9 and T10 inject through the `stillCurrent` recheck.
    struct RecheckFailure: Error {}

    /// Answers the owners' `stillCurrent` rechecks in call order. Both owners call the recheck
    /// twice before they begin or resume a shadow, and a third time before they publish. Call
    /// `failingCall` throws, so with 3 the throw lands on the pre-publish recheck, after begin
    /// or resume.
    actor RecheckScript {
        private var calls = 0
        private let failingCall: Int

        init(failingCall: Int) {
            self.failingCall = failingCall
        }

        func next() throws -> Bool {
            calls += 1
            if calls == failingCall { throw RecheckFailure() }
            return true
        }
    }
}
