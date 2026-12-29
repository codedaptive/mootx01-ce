// LocusDrawerCorpusContentSourceTests.swift
//
// `LocusDrawerCorpusContentSource` composes the `CorpusContentRecord` the one
// indexing engine consumes: verbatim `content` for both lanes, the
// `ssc_facts` column riding beside it for the engine's BM25 supplement. These
// tests pin that composition byte for byte and pin the column-to-record
// hand-off the enrichment stage depends on. One more test pins the order of
// the unbounded id list (`activeContentIDs()`): filedAt, then content by UTF-8
// bytes, then id compared case-insensitively, and that the bounded read
// (`activeContentIDs(limit:)`) returns a prefix of it at every limit; its Rust
// twin is rust/tests/intake_active_ids_tie_break.rs, the same bytes and
// sequence. The record's `filedAt` is the drawer's own filed date on both the
// single and the batched read, so a row with no vector keeps its date: the date
// every vector the engine files for it carries, never a write instant.
//
// Rust twin: rust/src/intake/locus_drawer_content_source.rs (`LocusDrawerContentSource`).

import CorpusKit
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import Testing

@testable import GeniusLocusKit
@testable import LocusKit

@Suite("LocusDrawerCorpusContentSource — record composition", .scratchDirectory)
struct LocusDrawerCorpusContentSourceTests {

    private static let owner = OwnerCredentials(ownerIdentifier: "adapter-owner")
    private static let addedBy = "adapter-test"
    private static let content = "Alice moved to Lisbon in March. She keeps bees."
    private static let facts = "entity: alice, place: lisbon"
    /// 2020-01-01T00:00:00Z and 2021-06-01T00:00:00Z: filed dates of old drawers.
    private static let filed2020 = Date(timeIntervalSince1970: 1_577_836_800)
    private static let filed2021 = Date(timeIntervalSince1970: 1_622_505_600)

    /// A fresh on-disk estate carrying one drawer with content and a stored
    /// `ssc_facts` value.
    private static func fixture() async throws -> (estate: LocusKit.Estate, drawerID: String) {
        let dir = TestScratch.directory
            .appendingPathComponent("glk-adapter-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: dir.appendingPathComponent("estate.sqlite3"), busyTimeout: 5.0)))
        let estate = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)

        let drawer = try await estate.capture(CaptureFrame(
            content: content,
            channel: .typed,
            room: "adapter-room",
            latticeAnchor: LatticeAnchor(udcCode: "004"),
            addedBy: addedBy,
            embeddingModelID: "no-embedding",
            lineageID: UUID()), now: filed2020)
        let written = try await estate.setSSCFacts(facts, for: drawer.id, now: filed2020)
        #expect(written == 1)
        return (estate, drawer.id)
    }

    private static func record(
        _ estate: LocusKit.Estate, _ id: String
    ) async throws -> CorpusContentRecord {
        let source = LocusDrawerCorpusContentSource(estate: estate)
        return try #require(try await source.record(for: id))
    }

    @Test("the record composes the verbatim content for both lanes")
    func recordComposesVerbatimContent() async throws {
        // Failure mode: an adapter that reaches for a text the schema no
        // longer stores (a distillate or an adornment) would change `text` or
        // set a dense composition; both must stay pinned to the column.
        let (estate, id) = try await Self.fixture()
        let rec = try await Self.record(estate, id)
        #expect(rec.text == Self.content)
        #expect(rec.denseCompositionText == nil)
        #expect(rec.effectiveDenseText == Self.content)
        #expect(rec.digest == CorpusContentDigest.digest(Self.content))
        #expect(rec.revision == 1)
    }

    @Test("the ssc_facts column rides the record for the BM25 supplement")
    func sscFactsRideTheRecord() async throws {
        // Failure mode: an adapter that drops the column leaves the engine
        // with no facts to tokenise, so every SSC term vanishes from BM25.
        let (estate, id) = try await Self.fixture()
        let rec = try await Self.record(estate, id)
        #expect(rec.sscFacts == Self.facts)
        // Clearing the column clears the record, so a regenerated NULL after
        // a content write is what the engine sees, never a stale value.
        _ = try await estate.setSSCFacts(nil, for: id, now: Self.filed2020)
        let cleared = try await Self.record(estate, id)
        #expect(cleared.sscFacts == nil)
        #expect(cleared.text == Self.content)
    }

    @Test("the id list orders by filedAt, then content bytes, then case-insensitive id")
    func activeContentIDsTieBreak() async throws {
        // Six drawers added straight to the store. C0, 0a and a0 tie on
        // filedAt and content and differ only by id; they are filed in an
        // order that is neither id order nor its reverse. The ids are spelled
        // in both cases, as a store holding Swift and Rust rows has them, so
        // their stored-byte order (0a, C0, a0) differs from their
        // case-insensitive order (0a, a0, C0). The paged read underneath walks
        // ids in stored-byte order, so a sort with no id key hands back 0a,
        // C0, a0. ff is filed last but carries the earliest filedAt, so
        // filedAt leads. 0b (NFC "caf\u{e9}") and 0c (NFD "cafe\u{301}") tie
        // on filedAt: Swift's String comparison calls them equal, but content
        // compares by UTF-8 bytes as Rust compares it, so the NFD one (byte
        // 0x65 before 0xC3) comes first although its id is the larger. Both
        // sort before "tied…". Expected: ff, 0c, 0b, 0a, a0, C0.
        let filed = [
            "C0000000-0000-4000-8000-000000000001",
            "0a000000-0000-4000-8000-000000000002",
            "a0000000-0000-4000-8000-000000000003",
            "ff000000-0000-4000-8000-000000000004",
            "0b000000-0000-4000-8000-000000000005",
            "0c000000-0000-4000-8000-000000000006",
        ]
        let content = [
            "tied intake row", "tied intake row", "tied intake row", "tied intake row",
            "caf\u{e9}", "cafe\u{301}",
        ]
        let readOrder = [filed[3], filed[5], filed[4], filed[1], filed[2], filed[0]]
        // The id-list read does not resolve nodes, so one fixed parent serves.
        let parent = "70000000-0000-4000-8000-000000000000"

        let dir = TestScratch.directory
            .appendingPathComponent("glk-intake-tie-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: dir.appendingPathComponent("estate.sqlite3"), busyTimeout: 5.0)))
        let estate = try await LocusKit.Estate.create(storage: storage, owner: Self.owner, now: fixedReferenceTime)
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        for (i, id) in filed.enumerated() {
            let filedAt = Date(timeIntervalSince1970: i == 3 ? 1_699_999_999 : 1_700_000_000)
            try await estate.store.addDrawer(Drawer(
                id: id, content: content[i], parentNodeId: parent, addedBy: Self.addedBy,
                filedAt: filedAt, eventTime: filedAt, embeddingModelID: "minilm-v6",
                udcCode: "001"), now: now)
        }

        let source = LocusDrawerCorpusContentSource(estate: estate)
        let ids = try await source.activeContentIDs()
        #expect(ids == readOrder)

        // The bounded read (`activeContentIDs(limit:)`, LIMIT in storage)
        // returns the same sequence cut at the limit. Limit 5 cuts inside the
        // three-way tie: a stored-byte id order would keep C0 there, the
        // case-insensitive order keeps a0. Rust twin:
        // `bounded_read_is_a_prefix_of_the_unbounded_read`.
        for limit in 0...(readOrder.count + 1) {
            let bounded = try await source.activeContentIDs(limit: limit)
            #expect(bounded == Array(readOrder.prefix(limit)), "limit \(limit)")
        }
    }

    /// A fresh on-disk estate holding one drawer per row, each added straight to
    /// the store so it keeps the filed date the row names. No row has a vector.
    private static func estateFiling(
        _ rows: [(id: String, filedAt: Date)]
    ) async throws -> LocusKit.Estate {
        let dir = TestScratch.directory
            .appendingPathComponent("glk-adapter-filed-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: dir.appendingPathComponent("estate.sqlite3"), busyTimeout: 5.0)))
        let estate = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        // The write instant of these rows, distinct from every filed date.
        let writeInstant = Date(timeIntervalSince1970: 1_800_000_000)
        // The row read does not resolve nodes, so one fixed parent serves.
        let parent = "70000000-0000-4000-8000-000000000000"
        for (index, row) in rows.enumerated() {
            try await estate.store.addDrawer(Drawer(
                id: row.id, content: "filed drawer \(index)", parentNodeId: parent,
                addedBy: Self.addedBy, filedAt: row.filedAt, eventTime: row.filedAt,
                embeddingModelID: "minilm-v6", udcCode: "001"), now: writeInstant)
        }
        return estate
    }

    @Test("a single record carries the drawer's filed date, not a later write instant")
    func singleRecordCarriesTheFiledDate() async throws {
        // Failure mode: a record stamped with the instant of a reindex files
        // every vector the engine writes for the drawer at that instant, so a
        // drawer filed in 2020 ranks as if it were filed on the reindex day.
        let id = "b0000000-0000-4000-8000-000000000001"
        let estate = try await Self.estateFiling([(id: id, filedAt: Self.filed2020)])
        let rec = try await Self.record(estate, id)
        #expect(rec.filedAt == Self.filed2020)
    }

    @Test("a batched read carries each record's own filed date")
    func batchedRecordsCarryEachFiledDate() async throws {
        // Failure mode: a batch that takes one date for every row files a
        // drawer filed in 2021 at the 2020 date of its neighbour.
        let early = "b0000000-0000-4000-8000-000000000002"
        let later = "b0000000-0000-4000-8000-000000000003"
        let estate = try await Self.estateFiling([
            (id: early, filedAt: Self.filed2020),
            (id: later, filedAt: Self.filed2021),
        ])
        let source = LocusDrawerCorpusContentSource(estate: estate)
        let records = try await source.records(for: [early, later])
        #expect(records[early]?.filedAt == Self.filed2020)
        #expect(records[later]?.filedAt == Self.filed2021)
    }
}
