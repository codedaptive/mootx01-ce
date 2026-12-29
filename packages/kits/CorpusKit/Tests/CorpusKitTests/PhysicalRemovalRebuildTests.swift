// PhysicalRemovalRebuildTests.swift
//
// Coverage for `CorpusContentEngine.rebuildAfterPhysicalRemoval(now:)`, the
// estate-maintenance rebuild that runs after content has been physically removed
// from its source. Physical removal journals no change: the source simply stops
// answering for the ID, so the engine learns of it only from `activeContentIDs()`.
//
// Contract the rebuild satisfies. After it runs, for every ID that was indexed
// before the removal and is no longer among the source's active IDs:
//   (a) no vector row remains for that ID under any slot's modelID, in lanes 0
//       and 1, in any generation of that model: the serving generation, a
//       superseded generation the publish left as pending-reclaim, or a building
//       shadow. One exception: a representation family (modelID, lane) that
//       another consumer also claims in the claims ledger is shared. The engine
//       does not delete it, so that ID's rows in it remain.
//   (b) `recall` does not return that ID;
//   (c) that ID is no longer in `indexedContentIDs()` and holds the tombstone
//       row the remove verb leaves (revision 0, empty digest, removed bit set,
//       no coverage bits); `indexCoverageAttestations()` lists that tombstone.
// For every surviving ID:
//   (d) it is still indexed and recallable by its own text.
// For a trainable (Random Indexing) slot, the rebuild retrains through a shadow
// generation and publishes it:
//   (e) the publish happens, and the serving generation holds rows only for
//       active IDs.
//   (f) a building shadow that an interrupted reindex left for the model is
//       resumed and published, not abandoned (CORPUSKIT_SPEC B-30), and no row
//       for the removed ID survives in it.
//
// Why the rebuild clears every generation: a stateless slot writes straight to the
// serving generation, and `recall` does not check the source, so a row left there
// is answered by recall. A trainable slot's superseded generation is not read by
// recall, but the publish keeps it on disk as pending-reclaim until a separate
// duty deletes it, so the removed ID's vectors would persist there in the meantime.
//
// Fixture notes:
// - `PhysicalRemovalSource.drop(_:)` removes a record and journals nothing; its
//   `changes(since:limit:)` returns the empty batch.
// - The deterministic provider hashes text. A recall query made with a record's
//   exact text reaches that record's own vector row at distance zero, so a recall
//   miss after the rebuild shows the row is gone, not that the probe missed.
//   Each recall probe is first shown to find the removed record before the drop.
// - Every rebuild and reindex is given the fixed `now` below; no test reads `Date()`.

import Testing
import Foundation
import Synchronization
import PersistenceKit
import SynapseKit
import CorpusKitProviders
import CorpusKitTestSupport
@_spi(EstateMaintenance) import CorpusKit

@Suite("PhysicalRemovalRebuild", .serialized, .scratchDirectory)
struct PhysicalRemovalRebuildTests {

    // MARK: - Stateless (non-trainable) slot

    /// Clause (a). The deterministic slot is stateless, so its rows for the removed
    /// record are written straight to the serving generation. The rebuild must leave
    /// none of them in lanes 0 and 1.
    @Test("stateless rebuild leaves no vector row for physically removed content")
    func statelessRebuildLeavesNoVectorRowForRemovedContent() async throws {
        let fixture = try await Self.indexedFixture(models: [.deterministic])

        let rowsBefore = try await Self.rowsOf(Self.removedID, fixture.storage)
        try #require(
            rowsBefore.contains { $0.modelID == Self.statelessModelID && $0.vectorIndex == 0 },
            "precondition: the removed record has a stateless lane-0 row before the rebuild")

        let removed = try await Self.physicallyRemove(fixture)
        try #require(removed == [Self.removedID], "precondition: exactly the removed record left the source")

        for id in removed {
            let rowsAfter = try await Self.rowsOf(id, fixture.storage)
            let stale = rowsAfter.filter {
                $0.modelID == Self.statelessModelID && Self.claimedLanes.contains($0.vectorIndex)
            }
            #expect(stale.isEmpty,
                    "stateless vector rows remain for physically removed \(id): \(stale)")
        }
    }

    /// Clause (b). Recall's vector lane answers from the rows of the serving generation
    /// and never checks the source, so a leftover row for the removed record shows up
    /// here. BM25 is rebuilt from the active records only, so the keyword lane cannot
    /// return the removed record; any hit that remains comes from the vector lane.
    @Test("stateless rebuild: recall does not return physically removed content")
    func statelessRebuildRecallDoesNotReturnRemovedContent() async throws {
        let fixture = try await Self.indexedFixture(models: [.deterministic])

        let hitsBefore = try await fixture.engine.recall(Self.removedText, limit: 10, now: Self.now).map(\.id)
        try #require(hitsBefore.contains(Self.removedID),
                     "precondition: recall finds the removed record by its exact text before the drop")

        let removed = try await Self.physicallyRemove(fixture)
        try #require(removed == [Self.removedID], "precondition: exactly the removed record left the source")

        let keywordHits = try await fixture.engine.bm25TopK(query: Self.removedText, limit: 10).map(\.id)
        #expect(!keywordHits.contains(Self.removedID),
                "keyword lane holds the physically removed record after the rebuild")

        let hitsAfter = try await fixture.engine.recall(Self.removedText, limit: 10, now: Self.now).map(\.id)
        #expect(!hitsAfter.contains(Self.removedID),
                "recall returns physically removed \(Self.removedID) after the rebuild")
    }

    /// Clause (c). The rebuild must end the removed record's index state the way the
    /// remove verb does: out of `indexedContentIDs()`, with the remove verb's tombstone
    /// row (revision 0, empty digest, removed bit set, no coverage or generation bits).
    /// The tombstone row stays listed by `indexCoverageAttestations()`, as it does after
    /// `removeContent(id:now:)`, so parity is asserted against that verb on a survivor.
    @Test("stateless rebuild tombstones physically removed content")
    func statelessRebuildTombstonesRemovedContent() async throws {
        let fixture = try await Self.indexedFixture(models: [.deterministic])

        let removed = try await Self.physicallyRemove(fixture)
        try #require(removed == [Self.removedID], "precondition: exactly the removed record left the source")

        let indexed = try await fixture.engine.indexedContentIDs()
        for id in removed {
            #expect(!indexed.contains(id), "\(id) is still in indexedContentIDs() after the rebuild")
        }

        // The reference end state: the remove verb applied to a surviving ID on the same engine.
        try await fixture.engine.removeContent(id: Self.keptID, now: Self.now)
        let states = try await fixture.engine.allIndexStates()
        let reference = try #require(states.first { $0.contentID == Self.keptID },
                                     "precondition: removeContent leaves a tombstone row")
        let attestations = try await fixture.engine.indexCoverageAttestations()
        let referenceAttestation = try #require(attestations.first { $0.contentID == Self.keptID })

        for id in removed {
            let state = try #require(states.first { $0.contentID == id },
                                     "\(id) has no index-state tombstone after the rebuild")
            #expect(state.revision == 0 && state.digest.isEmpty,
                    "\(id) tombstone carries revision \(state.revision), digest \(state.digest)")
            #expect(state.operationalBitmap == reference.operationalBitmap,
                    "\(id) bitmap \(state.operationalBitmap) differs from the remove verb's \(reference.operationalBitmap)")
            #expect(state.indexVersion == reference.indexVersion,
                    "\(id) index version \(state.indexVersion) differs from the remove verb's \(reference.indexVersion)")

            let attestation = try #require(attestations.first { $0.contentID == id })
            #expect(attestation.revision == referenceAttestation.revision
                        && attestation.digest == referenceAttestation.digest,
                    "\(id) attestation (\(attestation.revision), \(attestation.digest)) differs from the remove verb's")
        }
    }

    /// Clause (d). Surviving records keep their index state and stay recallable by their
    /// own text after the removal rebuild.
    @Test("stateless rebuild keeps surviving content indexed and recallable")
    func statelessRebuildKeepsSurvivorsIndexedAndRecallable() async throws {
        let fixture = try await Self.indexedFixture(models: [.deterministic])

        let removed = try await Self.physicallyRemove(fixture)
        try #require(removed == [Self.removedID], "precondition: exactly the removed record left the source")

        // A superset check, not equality: whether the removed ID is still indexed is clause (c),
        // and this clause must not depend on it.
        let indexed = Set(try await fixture.engine.indexedContentIDs())
        #expect(indexed.isSuperset(of: [Self.keptID, Self.otherKeptID]),
                "surviving IDs are not all indexed: \(indexed)")

        let survivors = [(id: Self.keptID, text: Self.keptText), (id: Self.otherKeptID, text: Self.otherKeptText)]
        for survivor in survivors {
            let hits = try await fixture.engine.recall(survivor.text, limit: 10, now: Self.now).map(\.id)
            #expect(hits.contains(survivor.id), "survivor \(survivor.id) is not recalled by its own text")
        }
    }

}
