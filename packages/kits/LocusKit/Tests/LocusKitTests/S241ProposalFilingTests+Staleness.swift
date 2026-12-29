// S241ProposalFilingTests+Staleness.swift: the digest freshness (stale proposal) tests of S241ProposalFilingTests.

import Foundation
import PersistenceKit
import Testing
@testable import LocusKit

extension S241ProposalFilingTests {

    /// Changes made after analysis make the proposal stale, for every covered field of either drawer.
    /// Fresh controls after stored-id and parent edits prove the row is found and its endpoint is active.
    @Test(arguments: Backend.allCases)
    func stale_after_each_covered_field_change(_ backend: Backend) async throws {
        let changes: [(name: String, source: Bool, column: String, value: TypedValue)] = [
            ("content", true, "content", .text("changed after analysis")),
            ("subject", false, "subject", .text("a subject set after analysis")),
            ("added_by", true, "addedBy", .text("someone-else")),
            ("event_time", true, "eventTime", .timestamp(S241Fixture.base.addingTimeInterval(7))),
            ("filed_at", false, "filedAt", .timestamp(S241Fixture.base.addingTimeInterval(9))),
            ("adjective_bitmap", true, "adjectiveBitmap", .bitmap(1 << 48)),
            ("operational_bitmap", false, "operationalBitmap", .bitmap(1 << 50)),
            ("tombstoned_at", false, "tombstonedAt", .timestamp(S241Fixture.tombstone)),
        ]
        for c in changes {
            let pair = try await S241Fixture.pair(backend)
            let request = try S241Fixture.request(pair)
            let drawerID = c.source ? pair.source.id : pair.target.id
            try await S241Fixture.setColumn(pair.storage, drawer: drawerID, c.column, c.value)
            let answer = try await pair.store.fileAtomicConflictProposal(request, now: S241Fixture.filedNow)
            #expect(S241Fixture.describe(answer) == "stale", "\(backend) \(c.name): a change after analysis is stale")
            #expect(try await S241Fixture.contradicts(pair.store).isEmpty, "\(backend) \(c.name): nothing is written")
        }

        // The digest keeps the stored id's case, while lookup accepts another UUID spelling.
        do {
            let pair = try await S241Fixture.pair(backend)
            let stored = pair.source.id
            let upper = stored.uppercased()
            let retained = try S241Fixture.request(pair)
            try await S241Fixture.setColumn(pair.storage, drawer: stored, "id", .text(upper))

            let retainedAnswer = try await pair.store.fileAtomicConflictProposal(retained, now: S241Fixture.filedNow)
            #expect(S241Fixture.describe(retainedAnswer) == "stale",
                    "\(backend): a request retained before the id case change is stale, got \(S241Fixture.describe(retainedAnswer))")
            #expect(try await S241Fixture.contradicts(pair.store).isEmpty, "\(backend): the stale request writes nothing")

            let fresh = Drawer(
                id: upper, content: pair.source.content, parentNodeId: pair.source.parentNodeId,
                addedBy: pair.source.addedBy, filedAt: S241Fixture.base, embeddingModelID: "test-model")
            let digests = try AtomicConflictProposalRequest.digests(
                source: fresh, target: pair.target, tier: 2, renewalIdentity: S241Fixture.renewalID)
            let request = AtomicConflictProposalRequest(
                sourceDrawerID: stored.lowercased(), targetDrawerID: pair.target.id,
                pairKey: S241Fixture.pairKey(stored, pair.target.id), tier: 2,
                renewalIdentity: S241Fixture.renewalID, label: S241Fixture.renewalID,
                replayIdentity: S241Fixture.replayOne, sourceDigest: digests.sourceDigest,
                evidenceDigest: digests.evidenceDigest, declineSuppresses: { _, _, _ in false })

            let answer = try await pair.store.fileAtomicConflictProposal(request, now: S241Fixture.filedNow)
            #expect(S241Fixture.describe(answer) == "created",
                    "\(backend): the lowercase spelling finds the upper-case stored drawer, got \(S241Fixture.describe(answer))")
            #expect(S241Fixture.tunnel(answer)?.sourceDrawerId == upper, "\(backend): the edge names the stored spelling")
            #expect(try await S241Fixture.contradicts(pair.store).count == 1, "\(backend): only the fresh request writes")
        }

        // An active destination room isolates parent-digest drift from endpoint rejection.
        do {
            let pair = try await S241Fixture.pair(backend)
            let retained = try S241Fixture.request(pair)
            let room = try await NodeStore(storage: pair.storage).createNode(
                displayName: "Room Two", parentId: pair.wing, now: S241Fixture.base)
            try await S241Fixture.setColumn(pair.storage, drawer: pair.source.id, "parent_node_id", .text(room.id.uuidString))

            let retainedAnswer = try await pair.store.fileAtomicConflictProposal(retained, now: S241Fixture.filedNow)
            #expect(S241Fixture.describe(retainedAnswer) == "stale",
                    "\(backend): a retained request whose parent moved is stale, got \(S241Fixture.describe(retainedAnswer))")
            #expect(try await S241Fixture.contradicts(pair.store).isEmpty, "\(backend): the stale request writes nothing")

            let moved = Drawer(
                id: pair.source.id, content: pair.source.content, parentNodeId: room.id.uuidString,
                addedBy: pair.source.addedBy, filedAt: S241Fixture.base, embeddingModelID: "test-model")
            let fresh = try await pair.store.fileAtomicConflictProposal(
                try S241Fixture.request(source: moved, target: pair.target), now: S241Fixture.filedNow)
            #expect(S241Fixture.describe(fresh) == "created", "\(backend): the moved room is an active endpoint")
            #expect(S241Fixture.tunnel(fresh)?.sourceRoom == "Room Two", "\(backend): the edge sits in the new room")
        }
    }

    /// Fields outside the digest's material are not covered, so changing them still files.
    @Test(arguments: Backend.allCases)
    func created_after_each_excluded_field_change(_ backend: Backend) async throws {
        let changes: [(name: String, source: Bool, column: String, value: TypedValue)] = [
            ("embedding_model", true, "embeddingModelID", .text("another-model")),
            ("provenance", true, "provenance", .bitmap(1 << 4)),
            ("lineage", false, "lineageID", .text(UUID().uuidString)),
            ("udc_code", true, "udcCode", .text("999.9")),
            ("udc_facets", false, "udcFacets", .text("facet")),
            ("wikidata_qid", true, "wikidataQID", .text("Q42")),
            ("ssc_facts", false, "ssc_facts", .text("{}")),
            ("source_file", true, "sourceFile", .text("notes.md")),
            ("chunk_index", false, "chunkIndex", .int(4)),
            ("removed_by_batch", true, "removedByBatch", .text("batch-7")),
            ("subject_pipeline_version", false, "subject_pipeline_version", .text("pipeline-2")),
            ("subject_at", true, "subject_at", .timestamp(S241Fixture.base.addingTimeInterval(3))),
        ]
        for c in changes {
            let pair = try await S241Fixture.pair(backend)
            let request = try S241Fixture.request(pair)
            let drawerID = c.source ? pair.source.id : pair.target.id
            try await S241Fixture.setColumn(pair.storage, drawer: drawerID, c.column, c.value)
            let answer = try await pair.store.fileAtomicConflictProposal(request, now: S241Fixture.filedNow)
            #expect(S241Fixture.describe(answer) == "created", "\(backend) \(c.name): an uncovered field does not stale the proposal")
        }
    }

    /// Replay is checked after freshness. A stale proposal whose exact replay exists, or
    /// whose exact replay is superseded, answers stale and never settled or existing.
    @Test(arguments: Backend.allCases)
    func stale_precedes_replay_and_settlement(_ backend: Backend) async throws {
        let live = try await S241Fixture.pair(backend)
        let liveRequest = try S241Fixture.request(live)
        _ = try await live.store.fileAtomicConflictProposal(liveRequest, now: S241Fixture.filedNow)
        try await S241Fixture.setColumn(live.storage, drawer: live.source.id, "content", .text("drifted"))
        let liveAnswer = try await live.store.fileAtomicConflictProposal(liveRequest, now: S241Fixture.filedNow)
        #expect(S241Fixture.describe(liveAnswer) == "stale", "\(backend): a drifted exact live replay is stale")
        #expect(try await S241Fixture.contradicts(live.store).count == 1, "\(backend): the drifted replay writes nothing")

        let superseded = try await S241Fixture.pair(backend)
        try await superseded.store.addTunnel(S241Fixture.edge(
            superseded, label: S241Fixture.stored(S241Fixture.renewalID, replay: S241Fixture.replayOne), raw: 2))
        let supersededRequest = try S241Fixture.request(superseded)
        try await S241Fixture.setColumn(superseded.storage, drawer: superseded.target.id, "subject", .text("drifted"))
        let supersededAnswer = try await superseded.store.fileAtomicConflictProposal(
            supersededRequest, now: S241Fixture.filedNow)
        #expect(S241Fixture.describe(supersededAnswer) == "stale",
                "\(backend): a drifted exact superseded replay is stale, not settled")
    }
}
