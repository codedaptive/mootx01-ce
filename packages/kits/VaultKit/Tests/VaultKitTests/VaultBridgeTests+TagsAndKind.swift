import Testing
import Foundation
import LocusKit
import GeniusLocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import VaultKit

// VaultBridgeTests: tags and non-default kinds as KG facts, and their export round trip.
// Over 150 lines: one suite extension keeping the tag and kind tests together; each imports one note through importNote and checks its KG facts.

extension VaultBridgeTests {

    // MARK: - Tags import: queryable and round-trip export

    @Test("tags import: each tag lands as a KG fact with 'tagged' predicate (hard-close #29-A)")
    func tagsImportAsKGFacts() async throws {
        let (kit, handle) = try await openEstate()
        let now = Date(timeIntervalSince1970: 1_790_000_000)
        let note = NoteIR(
            stableSourceKey: "notes/tagged-note",
            body: [Block(text: "A tagged note.")],
            tags: ["swift", "testing", "vaultkit"]
        )

        let mapping = DrawerMapping()
        var existingLineageIDs: Set<UUID> = []
        var existingSensitivity: [UUID: AdjectiveSensitivity] = [:]
        var existingTunnelSigs: Set<[UInt8]> = []
        // Empty prior-state maps: first import, no tombstones, no existing content.
        let tombstonedLineageIDs: Set<UUID> = []
        let existingContentByLineage: [UUID: String] = [:]
        let outcome = try await mapping.importNote(
            note, kit: kit, handle: handle,
            existingLineageIDs: existingLineageIDs,
            existingSensitivityByLineage: existingSensitivity,
            tombstonedLineageIDs: tombstonedLineageIDs,
            existingContentByLineage: existingContentByLineage,
            existingTunnelSignatures: &existingTunnelSigs,
            now: now
        )
        guard case .written = outcome else {
            Issue.record("expected .written outcome, got \(outcome)")
            return
        }

        let kgFacts = try await kit.recallKGFacts(handle)
        // 3 tags → 3 KG facts with subject "tag:<t>" and predicate "tagged".
        let tagFacts = kgFacts.filter { $0.subject.hasPrefix("tag:") && $0.predicate == "tagged" }
        #expect(tagFacts.count == 3, "three tags must produce three KG facts")
        let tagValues = Set(tagFacts.map { String($0.subject.dropFirst("tag:".count)) })
        #expect(tagValues == ["swift", "testing", "vaultkit"])
    }

    @Test("tags round-trip: import→export reconstructs tags from KG facts (hard-close #29-A)")
    func tagsRoundTrip() async throws {
        let (kit, handle) = try await openEstate()
        let now = Date(timeIntervalSince1970: 1_790_000_000)
        let note = NoteIR(
            stableSourceKey: "notes/tagged-note",
            body: [Block(text: "A tagged note.")],
            tags: ["alpha", "beta"]
        )

        let mapping = DrawerMapping()
        var existingLineageIDs: Set<UUID> = []
        var existingSensitivity: [UUID: AdjectiveSensitivity] = [:]
        var existingTunnelSigs: Set<[UInt8]> = []
        // Empty prior-state maps: first import, no tombstones, no existing content.
        let tombstonedLineageIDs: Set<UUID> = []
        let existingContentByLineage: [UUID: String] = [:]
        _ = try await mapping.importNote(
            note, kit: kit, handle: handle,
            existingLineageIDs: existingLineageIDs,
            existingSensitivityByLineage: existingSensitivity,
            tombstonedLineageIDs: tombstonedLineageIDs,
            existingContentByLineage: existingContentByLineage,
            existingTunnelSignatures: &existingTunnelSigs,
            now: now
        )

        // Export projects KG facts back into NoteIR.tags.
        let projection = try await mapping.export(kit: kit, handle: handle, now: now, scope: .believed)
        #expect(projection.notes.count == 1)
        let exported = try #require(projection.notes.first)
        // Tags must round-trip: the export must reconstruct the original tag set.
        #expect(Set(exported.tags) == Set(note.tags),
                "export must reconstruct tags from KG facts (hard-close #29-A round-trip)")
    }

    // MARK: - Non-default kind: KG fact and round-trip

    @Test("kind 'fact' lands as KG fact (hard-close #29-B)")
    func kindFactLandsAsKGFact() async throws {
        let (kit, handle) = try await openEstate()
        let now = Date(timeIntervalSince1970: 1_790_000_000)
        let note = NoteIR(
            stableSourceKey: "notes/fact-record",
            body: [Block(text: "Alice works at Acme.")],
            kind: "fact"
        )

        let mapping = DrawerMapping()
        var existingLineageIDs: Set<UUID> = []
        var existingSensitivity: [UUID: AdjectiveSensitivity] = [:]
        var existingTunnelSigs: Set<[UInt8]> = []
        // Empty prior-state maps: first import, no tombstones, no existing content.
        let tombstonedLineageIDs: Set<UUID> = []
        let existingContentByLineage: [UUID: String] = [:]
        let outcome = try await mapping.importNote(
            note, kit: kit, handle: handle,
            existingLineageIDs: existingLineageIDs,
            existingSensitivityByLineage: existingSensitivity,
            tombstonedLineageIDs: tombstonedLineageIDs,
            existingContentByLineage: existingContentByLineage,
            existingTunnelSignatures: &existingTunnelSigs,
            now: now
        )
        guard case .written = outcome else {
            Issue.record("expected .written outcome, got \(outcome)")
            return
        }

        let kgFacts = try await kit.recallKGFacts(handle)
        let kindFact = kgFacts.first { $0.subject == "record:kind" && $0.predicate == "is" }
        let found = try #require(kindFact, "kind 'fact' must produce a 'record:kind' KG fact")
        #expect(found.object == "fact")
    }

    @Test("kind 'journal' round-trips import→export (hard-close #29-B)")
    func kindJournalRoundTrips() async throws {
        let (kit, handle) = try await openEstate()
        let now = Date(timeIntervalSince1970: 1_790_000_000)
        let note = NoteIR(
            stableSourceKey: "notes/journal-entry",
            body: [Block(text: "Today I shipped the adapter.")],
            kind: "journal"
        )

        let mapping = DrawerMapping()
        var existingLineageIDs: Set<UUID> = []
        var existingSensitivity: [UUID: AdjectiveSensitivity] = [:]
        var existingTunnelSigs: Set<[UInt8]> = []
        // Empty prior-state maps: first import, no tombstones, no existing content.
        let tombstonedLineageIDs: Set<UUID> = []
        let existingContentByLineage: [UUID: String] = [:]
        _ = try await mapping.importNote(
            note, kit: kit, handle: handle,
            existingLineageIDs: existingLineageIDs,
            existingSensitivityByLineage: existingSensitivity,
            tombstonedLineageIDs: tombstonedLineageIDs,
            existingContentByLineage: existingContentByLineage,
            existingTunnelSignatures: &existingTunnelSigs,
            now: now
        )

        // Export must reconstruct `kind` from the KG fact.
        let projection = try await mapping.export(kit: kit, handle: handle, now: now, scope: .believed)
        let exported = try #require(projection.notes.first)
        #expect(exported.kind == "journal",
                "export must reconstruct kind from KG fact (hard-close #29-B round-trip)")
    }

    @Test("kind 'note' (default) produces NO 'record:kind' KG fact")
    func kindNoteProducesNoKGFact() async throws {
        let (kit, handle) = try await openEstate()
        let now = Date(timeIntervalSince1970: 1_790_000_000)
        let note = NoteIR(
            stableSourceKey: "notes/plain-note",
            body: [Block(text: "A plain note.")],
            kind: "note" // explicit default
        )

        let mapping = DrawerMapping()
        var existingLineageIDs: Set<UUID> = []
        var existingSensitivity: [UUID: AdjectiveSensitivity] = [:]
        var existingTunnelSigs: Set<[UInt8]> = []
        // Empty prior-state maps: first import, no tombstones, no existing content.
        let tombstonedLineageIDs: Set<UUID> = []
        let existingContentByLineage: [UUID: String] = [:]
        _ = try await mapping.importNote(
            note, kit: kit, handle: handle,
            existingLineageIDs: existingLineageIDs,
            existingSensitivityByLineage: existingSensitivity,
            tombstonedLineageIDs: tombstonedLineageIDs,
            existingContentByLineage: existingContentByLineage,
            existingTunnelSignatures: &existingTunnelSigs,
            now: now
        )

        let kgFacts = try await kit.recallKGFacts(handle)
        let kindFact = kgFacts.first { $0.subject == "record:kind" }
        #expect(kindFact == nil,
                "default kind 'note' must not produce a 'record:kind' KG fact (export default)")
    }
}
