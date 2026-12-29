import CorpusKit
import CorpusKitProviders
import CorpusKitTestSupport
import Foundation
import PersistenceKit
import SynapseKit
import Testing

@Suite("OpenWritesNothing", .serialized, .scratchDirectory)
struct OpenWritesNothingTests {
    @Test func cleanPopulatedCorpusOpenWritesNothing() async throws {
        let url = estateURL()
        let base = try storage(url)
        let corpus = try await twoSlotCorpus(base, trace: TrainingTrace())
        try await corpus.ingest(textS, sourceID: sourceS, now: tIngest)
        try await corpus.ingest(textT, sourceID: sourceT, now: tIngest)
        try await corpus.ingest("a third source", sourceID: "source-U", now: tIngest)
        try await corpus.expunge(sourceID: sourceS, now: tExpunge)
        try #require(!(try await rowsIfPresent(base, table: CorpusErasureStore.tableName)).isEmpty)
        let probe = try DataVersionProbe(url)
        let before = try probe.version()
        let recorder = RowRecordingStorage(inner: try storage(url))
        _ = try await twoSlotCorpus(recorder, trace: TrainingTrace())
        #expect(recorder.writes.isEmpty, "unexpected writes: \(recorder.writes)")
        #expect(try probe.version() == before)
    }

    @Test func missingOrStaleMerkleRootWrittenOnceOnOpen() async throws {
        let url = estateURL()
        let base = try storage(url)
        let corpus = try await twoSlotCorpus(base, trace: TrainingTrace())
        try await corpus.ingest(textS, sourceID: sourceS, now: tIngest)
        try await corpus.ingest(textT, sourceID: sourceT, now: tIngest)
        try await corpus.ingest("a third source", sourceID: "source-U", now: tIngest)
        _ = try await twoSlotCorpus(base, trace: TrainingTrace())
        let original = try await rowsIfPresent(base, table: "corpus_metadata")
        var roots: [String: TypedValue] = [:]
        for row in original {
            if case let .text(id)? = row["source_id"], case let .blob(root)? = row["merkle_root"] {
                #expect(root.count == 32)
                roots[id] = .blob(root)
            }
        }
        try #require(Set(roots.keys) == [sourceS, sourceT, "source-U"])
        let wrongRoot = TypedValue.blob(Data(repeating: 0x5a, count: 32))
        try #require(roots[sourceT] != wrongRoot)
        let sourceColumn = Column(table: "corpus_metadata", name: "source_id")
        #expect(try await base.rowStore.delete(table: "corpus_metadata", where: .eq(sourceColumn, .text(sourceS))) == 1)
        #expect(try await base.rowStore.update(table: "corpus_metadata", values: ["merkle_root": wrongRoot],
            where: .eq(sourceColumn, .text(sourceT))) == 1)
        let first = RowRecordingStorage(inner: try storage(url))
        _ = try await twoSlotCorpus(first, trace: TrainingTrace())
        #expect(first.writes.count == 2, "unexpected writes: \(first.writes)")
        #expect(first.writes.allSatisfy { $0.surface == "row" && $0.operation == "upsert" && $0.table == "corpus_metadata" })
        #expect(Set(first.writes.compactMap { write -> String? in
            if case let .text(id)? = write.values["source_id"] { return id }; return nil
        }) == [sourceS, sourceT])
        let restored = try await rowsIfPresent(base, table: "corpus_metadata")
        for id in [sourceS, sourceT] {
            let row = try #require(restored.first { $0["source_id"] == .text(id) })
            #expect(row["merkle_root"] == roots[id])
        }
        let probe = try DataVersionProbe(url)
        let before = try probe.version()
        let second = RowRecordingStorage(inner: try storage(url))
        _ = try await twoSlotCorpus(second, trace: TrainingTrace())
        #expect(second.writes.isEmpty, "second open writes: \(second.writes)")
        #expect(try probe.version() == before)
    }

    @Test func cleanEngineOpenWithHeldForeignClaimWritesNothing() async throws {
        let fixture = try await engineFixture()
        let probe = try DataVersionProbe(fixture.url)
        let before = try probe.version()
        let recorder = RowRecordingStorage(inner: try storage(fixture.url))
        try await openEngine(recorder)
        #expect(recorder.writes.isEmpty, "unexpected writes: \(recorder.writes)")
        #expect(try probe.version() == before)
    }

    @Test func pendingErasureOpenWritesOnlyThatCleanup() async throws {
        let fixture = try await pendingErasureFixture()
        let allowed = Set(fixture.covered.map { $0.uuidString.lowercased() })
        for table in ["iix_doclens", "vectors"] {
            let rows = try await rowsIfPresent(fixture.base, table: table)
            try #require(rows.contains { row in
                if case let .text(id)? = row["item_id"] { return allowed.contains(id.lowercased()) }
                return false
            }, "precondition: covered chunks still have \(table) rows")
        }
        let first = RowRecordingStorage(inner: try storage(fixture.url))
        _ = try await twoSlotCorpus(first, trace: TrainingTrace())
        #expect(!first.writes.isEmpty, "pending erasure performed no cleanup")
        for write in first.writes {
            #expect(isCleanup(write, allowed: allowed), "unexpected write: \(write)")
        }
        for table in ["iix_termfreqs", "iix_doclens", "vectors"] {
            let rows = try await rowsIfPresent(first, table: table)
            #expect(!rows.contains { row in
                if case let .text(id)? = row["item_id"] { return allowed.contains(id.lowercased()) }
                return false
            }, "covered rows remain in \(table)")
        }
        let probe = try DataVersionProbe(fixture.url)
        let before = try probe.version()
        let second = RowRecordingStorage(inner: try storage(fixture.url))
        _ = try await twoSlotCorpus(second, trace: TrainingTrace())
        #expect(second.writes.isEmpty, "second open writes: \(second.writes)")
        #expect(try probe.version() == before)
    }

    @Test func pendingTombstoneReleaseOpenWritesOnlyThatCleanup() async throws {
        let fixture = try await engineFixture()
        let claims = VectorRepresentationClaims(storage: fixture.base)
        for key in fixture.keys { try await claims.releaseClaim(consumer: Self.foreignConsumer, key: key) }
        let first = RowRecordingStorage(inner: try storage(fixture.url))
        try await openEngine(first)
        #expect(!first.writes.isEmpty, "pending tombstone performed no cleanup")
        for write in first.writes {
            let vectorDelete = write.surface == "row" && write.operation == "delete" && write.table == "vectors"
                && restrictedKeys(write.predicate, column: "item_id") == [Self.tombstoneID]
            var bitClear = false
            if write.surface == "row", write.operation == "update", write.table == "corpus_index_state",
               restrictedKeys(write.predicate, column: "content_id") == [Self.tombstoneID],
               write.values.count == 1 {
                switch write.values["operational_bitmap"] {
                case let .int(bitmap)?, let .bitmap(bitmap)?:
                    bitClear = bitmap == (fixture.bitmap & ~Int64(65536))
                default: break
                }
            }
            #expect(vectorDelete || bitClear, "unexpected write: \(write)")
        }
        let vectors = try await first.rowStore.query(table: "vectors", where: .eq(
            Column(table: "vectors", name: "item_id"), .text(Self.tombstoneID)), orderBy: [], limit: nil, offset: nil)
        #expect(vectors.isEmpty, "tombstone vectors remain after release")
        let states = try await first.rowStore.query(table: "corpus_index_state", where: .eq(
            Column(table: "corpus_index_state", name: "content_id"), .text(Self.tombstoneID)), orderBy: [], limit: nil, offset: nil)
        let state = try #require(states.first)
        #expect(state["operational_bitmap"] == .bitmap(fixture.bitmap & ~Int64(65536)))
        let probe = try DataVersionProbe(fixture.url)
        let before = try probe.version()
        let second = RowRecordingStorage(inner: try storage(fixture.url))
        try await openEngine(second)
        #expect(second.writes.isEmpty, "second open writes: \(second.writes)")
        #expect(try probe.version() == before)
    }
}
