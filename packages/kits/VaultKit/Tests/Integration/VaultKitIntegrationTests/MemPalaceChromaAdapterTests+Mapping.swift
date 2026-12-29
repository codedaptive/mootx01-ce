import Testing
import Foundation
import LocusKit
import GeniusLocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import VaultKit

// Over 150 lines: one suite extension keeping the chroma, tunnel and KG mapping tests over one fixture palace together.

extension MemPalaceChromaAdapterTests {
    // MARK: - Deterministic shape

    @Test("fixture palace maps all three stores, sorted by stable key bytes")
    func fixtureShape() throws {
        let notes = try fixtureNotes()
        // 5 chroma rows + 2 tunnels + 2 KG entities + 2 KG triples.
        #expect(notes.count == 11)
        #expect(notes.map(\.stableSourceKey) == [
            "aaaa000011112222",
            "bbbb000011112222",
            "closet_clarity_0004",
            "closet_entities_0005",
            "diary_fulcrum_0002",
            "drawer_alpha_0001",
            "drawer_min_0003",
            "fleet",
            "skippy",
            "t_fleet_works_with_skippy_0001",
            "t_minimal_0002",
        ])
        #expect(notes.map(\.kind) == [
            "tunnel", "tunnel",
            "closet_summary", "closet_summary",
            "diary_entry", "drawer", "drawer",
            "kg_entity", "kg_entity",
            "kg_triple", "kg_triple",
        ])
    }

    // MARK: - Store 1: chroma rows

    @Test("full drawer row: verbatim frontmatter, placement, entities facts, source")
    func fullDrawerRow() throws {
        let note = try note("drawer_alpha_0001", in: try fixtureNotes())
        #expect(note.kind == "drawer")
        #expect(note.body == [Block(kind: "markdown", text: "Alpha decision content with detail.")])
        // Frontmatter keys VERBATIM, no prefixes; numerics in SQLite's
        // own text form (the float determinism anchor).
        #expect(note.frontmatter == [
            "wing": "mootx01",
            "hall": "hall_general",
            "room": "decisions",
            "filed_at": "2026-05-04T19:58:47.837740",
            "source_file": "notes/alpha.md",
            "source_mtime": "1746678432.25",
            "chunk_index": "0",
            "added_by": "skippy",
            "normalize_version": "3",
            "entities": "Fleet;Skippy",
        ])
        #expect(note.pathComponents == ["mootx01", "hall_general", "decisions"])
        #expect(note.originalPath == "mootx01/hall_general/decisions")
        // filed_at normalized: microseconds truncated to milliseconds, UTC.
        #expect(note.originDate?.iso8601 == "2026-05-04T19:58:47.837Z")
        #expect(note.source == SourceRef(path: "notes/alpha.md", contentHash: ""))
        // entities → one mention fact per name, anchored to this note.
        #expect(note.facts == [
            FactIR(subject: "Fleet", predicate: "mentioned_in", object: "drawer_alpha_0001"),
            FactIR(subject: "Skippy", predicate: "mentioned_in", object: "drawer_alpha_0001"),
        ])
        #expect(note.links.isEmpty)
        #expect(note.tags.isEmpty)
        #expect(note.scope.isEmpty)
        #expect(note.mootID == nil)
    }

    @Test("diary row: kind diary_entry, diary keys verbatim")
    func diaryRow() throws {
        let note = try note("diary_fulcrum_0002", in: try fixtureNotes())
        #expect(note.kind == "diary_entry")
        #expect(note.frontmatter["type"] == "diary_entry")
        #expect(note.frontmatter["date"] == "2026-05-08")
        #expect(note.frontmatter["agent"] == "skippy")
        #expect(note.frontmatter["topic"] == "handoff")
        #expect(note.originDate?.iso8601 == "2026-05-08T04:27:12.542Z")
        #expect(note.pathComponents == ["fulcrum", "hall_diary", "diary"])
        #expect(note.source == nil)
    }

    @Test("minimal drawer row: no hall, CURRENT_TIMESTAMP filed_at shape")
    func minimalDrawerRow() throws {
        let note = try note("drawer_min_0003", in: try fixtureNotes())
        #expect(note.kind == "drawer")
        #expect(note.pathComponents == ["mootx01", "storage"])
        #expect(note.originalPath == "mootx01/storage")
        // " " separator normalized to "T", fraction synthesized.
        #expect(note.originDate?.iso8601 == "2026-04-28T02:48:07.000Z")
        #expect(note.facts.isEmpty)
    }

    @Test("closet rows: kind closet_summary, drawer_count rides verbatim")
    func closetRows() throws {
        let notes = try fixtureNotes()
        let clarity = try note("closet_clarity_0004", in: notes)
        #expect(clarity.kind == "closet_summary")
        #expect(clarity.frontmatter["drawer_count"] == "12")
        #expect(clarity.body.first?.text == "clarity|Fleet|summary of twelve drawers")

        let entities = try note("closet_entities_0005", in: notes)
        #expect(entities.kind == "closet_summary")
        #expect(entities.facts == [
            FactIR(subject: "Not", predicate: "mentioned_in", object: "closet_entities_0005"),
            FactIR(subject: "Skippy", predicate: "mentioned_in", object: "closet_entities_0005"),
        ])
        // Microsecond fraction truncates, not rounds: .000001 → .000.
        #expect(entities.originDate?.iso8601 == "2026-05-01T00:00:00.000Z")
    }

    // MARK: - Store 2: tunnels

    @Test("labeled tunnel: wikilink to target, endpoints in frontmatter")
    func labeledTunnel() throws {
        let note = try note("aaaa000011112222", in: try fixtureNotes())
        #expect(note.kind == "tunnel")
        #expect(note.body == [Block(kind: "markdown", text: "Decision informs diary handoff")])
        #expect(note.links == [WikiLink(
            target: "fulcrum/diary", alias: nil, raw: "Decision informs diary handoff")])
        #expect(note.frontmatter == [
            "source_wing": "mootx01",
            "source_room": "decisions",
            "target_wing": "fulcrum",
            "target_room": "diary",
            "created_at": "2026-05-29T08:38:47.205501+00:00",
        ])
        #expect(note.pathComponents == ["mootx01", "decisions"])
        #expect(note.originalPath == "mootx01/decisions")
        // "+00:00" offset stripped, microseconds truncated.
        #expect(note.originDate?.iso8601 == "2026-05-29T08:38:47.205Z")
    }

    @Test("unlabeled tunnel: endpoint fallback keeps body and link non-empty (I-5)")
    func unlabeledTunnel() throws {
        let note = try note("bbbb000011112222", in: try fixtureNotes())
        #expect(note.body == [Block(kind: "markdown", text: "fulcrum/diary -> mootx01/storage")])
        #expect(note.links == [WikiLink(
            target: "mootx01/storage", alias: nil, raw: "fulcrum/diary -> mootx01/storage")])
        #expect(note.frontmatter["created_at"] == nil)
        #expect(note.originDate == nil)
    }

    // MARK: - Store 3: knowledge graph

    @Test("KG entity rows: name/type/properties verbatim, placed under knowledge_graph/entities")
    func kgEntityRows() throws {
        let notes = try fixtureNotes()
        let skippy = try note("skippy", in: notes)
        #expect(skippy.kind == "kg_entity")
        #expect(skippy.body == [Block(kind: "markdown", text: "Skippy")])
        #expect(skippy.frontmatter == [
            "name": "Skippy",
            "type": "agent",
            "properties": "{\"role\": \"ai\"}",
            "created_at": "2026-04-28 02:50:08",
        ])
        #expect(skippy.pathComponents == ["knowledge_graph", "entities"])
        #expect(skippy.originDate?.iso8601 == "2026-04-28T02:50:08.000Z")
        #expect(skippy.facts.isEmpty)
    }

    @Test("KG triple rows: FactIR with validity window + confidence, provenance in frontmatter")
    func kgTripleRows() throws {
        let notes = try fixtureNotes()
        let full = try note("t_fleet_works_with_skippy_0001", in: notes)
        #expect(full.kind == "kg_triple")
        #expect(full.body == [Block(kind: "markdown", text: "fleet works_with skippy")])
        // Explicit types keep the type-checker off the #expect closure's literals.
        let fullFacts: [FactIR] = [FactIR(
            subject: "fleet", predicate: "works_with", object: "skippy",
            validFrom: "2026-04-27", validTo: nil, confidence: 1.0)]
        #expect(full.facts == fullFacts)
        let fullFrontmatter: [String: String] = [
            "source_closet": "closet_clarity_0004",
            "source_file": "notes/alpha.md",
            "source_drawer_id": "drawer_alpha_0001",
            "adapter_name": "general",
            "extracted_at": "2026-04-28 02:48:07",
        ]
        #expect(full.frontmatter == fullFrontmatter)
        #expect(full.source == SourceRef(path: "notes/alpha.md", contentHash: ""))
        #expect(full.pathComponents == ["knowledge_graph", "triples"])
        #expect(full.originDate?.iso8601 == "2026-04-28T02:48:07.000Z")

        let minimal = try note("t_minimal_0002", in: notes)
        #expect(minimal.body == [Block(kind: "markdown", text: "skippy knows fleet")])
        let minimalFacts: [FactIR] = [FactIR(
            subject: "skippy", predicate: "knows", object: "fleet",
            validFrom: nil, validTo: nil, confidence: 0.75)]
        #expect(minimal.facts == minimalFacts)
        #expect(minimal.frontmatter.isEmpty)
        #expect(minimal.source == nil)
        #expect(minimal.originDate == nil)
    }

    // MARK: - Timestamp normalization

    @Test("canonicalISO8601: the four MemPalace shapes + rejections")
    func timestampNormalization() {
        let f = MemPalaceChromaAdapter.canonicalISO8601(fromMemPalace:)
        // Naive microseconds (filed_at) — truncate to milliseconds, UTC.
        #expect(f("2026-05-08T04:27:12.542283") == "2026-05-08T04:27:12.542Z")
        // Explicit UTC offset (tunnel created_at).
        #expect(f("2026-05-29T08:38:47.205501+00:00") == "2026-05-29T08:38:47.205Z")
        // SQLite CURRENT_TIMESTAMP (KG rows).
        #expect(f("2026-04-28 02:48:07") == "2026-04-28T02:48:07.000Z")
        // Date-only (diary `date`).
        #expect(f("2026-05-08") == "2026-05-08T00:00:00.000Z")
        // Short fraction pads; trailing Z accepted.
        #expect(f("2026-05-08T04:27:12.5") == "2026-05-08T04:27:12.500Z")
        #expect(f("2026-05-08T04:27:12.542Z") == "2026-05-08T04:27:12.542Z")
        // Non-UTC offsets are rejected (no tz arithmetic), as is garbage.
        #expect(f("2026-05-08T04:27:12+02:00") == nil)
        #expect(f("2026-05-08T04:27:12-05:00") == nil)
        #expect(f("not a date") == nil)
        #expect(f("2026-05-08T04:27") == nil)
        #expect(f("") == nil)
    }

    // MARK: - Read-only direction

    @Test("fromIR is rejected: MemPalace is a source, never a destination")
    func writeDirectionRejected() {
        #expect(throws: VaultKitError.self) {
            try MemPalaceChromaAdapter().fromIR([], to: PalaceImportTestSupport.fixturePalaceURL)
        }
    }

    @Test("missing chroma store throws adapterError, not silence")
    func missingChromaThrows() {
        let bogus = FileManager.default.temporaryDirectory
            .appendingPathComponent("no-palace-\(UUID().uuidString)")
        #expect(throws: VaultKitError.self) {
            _ = try MemPalaceChromaAdapter().toIR(vaultURL: bogus)
        }
    }
}
