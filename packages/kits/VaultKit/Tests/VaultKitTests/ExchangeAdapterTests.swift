import Testing
import Foundation
import LocusKit
import GeniusLocusKit
@testable import VaultKit
import VaultKitTestSupport

// The ExchangeAdapter fixtures, and the decode and CorpusProjection tests.
// The encode tests are in `ExchangeAdapterTests+Encode.swift`, the import
// (adapter → `VaultBridge.importVault`) tests in `ExchangeAdapterTests+Import.swift`
// and the pathComponents tests in `ExchangeAdapterTests+PathComponents.swift`.
// The tests that write export files to temp directories are
// `ExchangeAdapterDiskTests` and `ExchangeAdapterStagingTests` in the
// integration target.
//
// Two shared cross-language conformance vectors: the golden fixture
// `Fixtures/exchange_export_golden.json` (decode mapping) and the
// canonical fixture `Fixtures/exchange_export_canonical.json` (the
// byte-exact canonical encode of the golden fixture). Every port's suite
// loads the same files and asserts the same decoded values and identical
// encoded bytes. Any change to a fixture must keep all suites green.

@Suite("ExchangeAdapter decode + projection + import pipeline")
struct ExchangeAdapterTests {

    // MARK: - Fixtures

    /// Path of the shared golden fixture, resolved relative to this source file
    /// so no Package.swift resource processing is needed.
    static var fixtureURL: URL {
        URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .appendingPathComponent("Fixtures/exchange_export_golden.json")
    }

    /// Path of the canonical write-side fixture: the byte-exact canonical
    /// re-encode of the golden fixture. Every port asserts the same bytes:
    /// the cross-language byte-identity contract for `encode`.
    static var canonicalFixtureURL: URL {
        URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .appendingPathComponent("Fixtures/exchange_export_canonical.json")
    }

    // MARK: - Decode: golden fixture

    @Test("golden fixture decodes: name, sorted keys, field mapping")
    func goldenFixtureDecodes() throws {
        let data = try Data(contentsOf: Self.fixtureURL)
        let export = try ExchangeAdapter().decode(data)

        #expect(export.name == "golden-palace")
        // Deterministic order: sorted by stableSourceKey even though the
        // fixture lists drawer-002 first.
        #expect(export.notes.map(\.stableSourceKey) == ["drawer-001", "drawer-002", "drawer-003"])

        let full = export.notes[0]
        #expect(full.flattenedBody == "Alice works at Acme.")
        #expect(full.body == [Block(kind: "markdown", text: "Alice works at Acme.")])
        #expect(full.tags == ["org", "people"])
        #expect(full.facts == [FactIR(
            subject: "alice", predicate: "works_at", object: "acme",
            validFrom: "2024-03-04T05:06:07.000Z", confidence: 0.9)])
        #expect(full.pathComponents == ["work", "people"])
        #expect(full.originalPath == "work/people")
        #expect(full.scope == ["agentId": "ag-7"])
        #expect(full.kind == "fact")
    }

    @Test("absent extended fields land their documented defaults")
    func absentExtendedFieldsLandDefaults() throws {
        let data = try Data(contentsOf: Self.fixtureURL)
        let export = try ExchangeAdapter().decode(data)

        // drawer-002 carries only id/content/tags — the flat shape.
        let flat = export.notes[1]
        #expect(flat.tags == [])
        #expect(flat.facts == [])
        #expect(flat.pathComponents == [])
        #expect(flat.originalPath == "")
        #expect(flat.scope == [:])
        #expect(flat.kind == "note")
        #expect(flat.frontmatter == [:])
        #expect(flat.links == [])
        #expect(flat.mootID == nil)
    }

    @Test("tags key may be omitted entirely")
    func tagsKeyMayBeOmitted() throws {
        let json = #"{ "name": "n", "entries": [ { "id": "a", "content": "c" } ] }"#
        let export = try ExchangeAdapter().decode(Data(json.utf8))
        #expect(export.notes.count == 1)
        #expect(export.notes[0].tags == [])
    }

    @Test("malformed JSON and missing required fields throw")
    func malformedExportThrows() {
        let adapter = ExchangeAdapter()
        // Not JSON at all.
        #expect(throws: (any Error).self) {
            _ = try adapter.decode(Data("not json".utf8))
        }
        // Missing required `content`.
        #expect(throws: (any Error).self) {
            _ = try adapter.decode(Data(#"{ "name": "n", "entries": [ { "id": "a" } ] }"#.utf8))
        }
        // Missing required top-level `name`.
        #expect(throws: (any Error).self) {
            _ = try adapter.decode(Data(#"{ "entries": [] }"#.utf8))
        }
    }

    @Test("toIR reads the export file and returns the notes")
    func toIRReadsFile() throws {
        let notes = try ExchangeAdapter().toIR(vaultURL: Self.fixtureURL)
        #expect(notes.map(\.stableSourceKey) == ["drawer-001", "drawer-002", "drawer-003"])
    }

    // MARK: - CorpusProjection

    @Test("projection maps notes back to ExternalCorpus entries")
    func projectionMapsNotes() throws {
        let data = try Data(contentsOf: Self.fixtureURL)
        let export = try ExchangeAdapter().decode(data)
        let corpus = CorpusProjection.externalCorpus(name: export.name, notes: export.notes)

        #expect(corpus.name == "golden-palace")
        #expect(corpus.entries.count == 3)
        #expect(corpus.entries[0] == ExternalEntry(
            id: "drawer-001", content: "Alice works at Acme.", tags: ["org", "people"]))
        #expect(corpus.entries.map(\.id) == export.notes.map(\.stableSourceKey))
    }
}
