// Peer suite for CorpusKitSync.manifest (Sources/CorpusKit/CorpusKitSync.swift).
// The factory is pure: it builds the per-estate SyncManifest the sync layer
// uses for CorpusKit's synced tables. These assertions pin the manifest
// shape: kit id, schema version 2, the two synced tables (`chunks` and
// `corpus_erasures`), and the append-only conflict policy both tables use.
// The erasure table is the replicated erasure fact (S-211): a scrub is local,
// and the fact that a source was erased travels as its own row.

import Testing
import CorpusKit
import ConvergenceKit

@Suite("SyncManifest")
struct SyncManifestTests {

    /// The manifest names CorpusKit and carries synced-shape version 2: the
    /// synced schema gained the `corpus_erasures` table (Playground Rule 8).
    @Test func manifestIdentifiesCorpusKit() {
        let manifest = CorpusKitSync.manifest(zoneIdentifier: "estate-1")
        #expect(manifest.kitID == "CorpusKit")
        #expect(manifest.schemaVersion == 2)
    }

    @Test func manifestEchoesZoneIdentifier() {
        let manifest = CorpusKitSync.manifest(zoneIdentifier: "zone-XYZ")
        #expect(manifest.zoneIdentifier == "zone-XYZ")
    }

    /// G9: exactly two synced tables, `chunks` and `corpus_erasures`, each
    /// keyed by `id`.
    @Test func manifestHasChunksAndErasuresTables() {
        let manifest = CorpusKitSync.manifest(zoneIdentifier: "estate-1")
        #expect(manifest.tables.count == 2)
        #expect(Set(manifest.tables.map(\.name)) == ["chunks", "corpus_erasures"])
        let chunks = manifest.tables.first { $0.name == "chunks" }
        #expect(chunks?.primaryKeyColumn == "id")
    }

    /// `chunks` is unchanged by the erasure table: bidirectional, append-only.
    @Test func chunksTableIsBidirectionalAppendOnly() {
        let manifest = CorpusKitSync.manifest(zoneIdentifier: "estate-1")
        let table = manifest.tables.first { $0.name == "chunks" }
        #expect(table?.direction == .bidirectional)
        #expect(table?.conflictPolicy == .appendOnly)
        #expect(table?.allowsTombstones == false)
    }

    /// G9: the erasure fact table is bidirectional, append-only, keyed by
    /// `id`, and never tombstoned (the record is never retracted).
    @Test func erasuresTableIsBidirectionalAppendOnlyWithoutTombstones() throws {
        let manifest = CorpusKitSync.manifest(zoneIdentifier: "estate-1")
        let table = try #require(manifest.tables.first { $0.name == "corpus_erasures" })
        #expect(table.direction == .bidirectional)
        #expect(table.conflictPolicy == .appendOnly)
        #expect(table.primaryKeyColumn == "id")
        #expect(table.allowsTombstones == false)
    }
}
