import Testing
import Foundation
import LocusKit
import GeniusLocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import VaultKit

// MemPalaceChromaAdapter conformance tests.
//
// Exercises the shared fixture palace
// `Tests/VaultKitTests/Fixtures/mempalace/` (palace/chroma.sqlite3 + tunnels.json +
// knowledge_graph.sqlite3 — regenerate with `generate_fixture.sh`).
// Every port's suite loads the same fixture files and asserts the same
// values: the cross-language field-mapping conformance contract. Any change to
// the fixture or the mapping must keep all suites green.
// This file holds the setup helpers; the tests are in +Mapping.swift (field
// mapping), +Limits.swift (import bounds) and +Import.swift (bridge import
// and the live palace).
@Suite("MemPalaceChromaAdapter")
struct MemPalaceChromaAdapterTests {

    func fixtureNotes() throws -> [NoteIR] {
        try MemPalaceChromaAdapter().toIR(vaultURL: PalaceImportTestSupport.fixturePalaceURL)
    }

    func note(_ key: String, in notes: [NoteIR]) throws -> NoteIR {
        try #require(notes.first { $0.stableSourceKey == key })
    }

    /// Copy the fixture palace into a fresh temp directory so a test can
    /// oversize or corrupt one store without touching the shared fixture
    /// that every other test in both ports asserts against.
    func temporaryPalaceCopy() throws -> URL {
        let root = URL(fileURLWithPath: NSTemporaryDirectory())
            .appendingPathComponent("mempalace-bounds-\(UUID().uuidString)")
        // The caller's defer is registered only after this returns, so a throw
        // from the copy must remove the partial copy here.
        var copied = false
        defer { if !copied { try? FileManager.default.removeItem(at: root) } }
        try FileManager.default.copyItem(at: PalaceImportTestSupport.fixturePalaceURL, to: root)
        copied = true
        return root
    }

    /// The message of the `VaultKitError` a bounded import threw, or a
    /// recorded failure when it did not throw at all.
    func limitErrorMessage(
        _ operation: () throws -> some Any
    ) -> String {
        do {
            _ = try operation()
            Issue.record("expected the import limit to reject this palace")
            return ""
        } catch {
            return "\(error)"
        }
    }

    /// Whether the expected MemPalace Chroma database path exists.
    static var livePalaceExists: Bool {
        FileManager.default.fileExists(atPath: FileManager.default.homeDirectoryForCurrentUser
            .appendingPathComponent(".mempalace/palace/chroma.sqlite3").path)
    }
}
