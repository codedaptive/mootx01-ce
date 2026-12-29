import Foundation
import LocusKit
import Testing
@testable import VaultKit

@Suite("ResidentRestartDecision")
struct ResidentRestartDecisionTests {
    private let rowID = "12345678-1234-1234-1234-123456789abc"
    private let otherID = "22345678-1234-1234-1234-123456789abc"
    private let hash = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"

    private func decision(text: String, row: String) -> ResidentRestartDecision {
        ResidentRestartDecision.decide(
            stamp: .init(sha256: hash, drawerID: rowID), manifestVersion: 2, vaultText: text,
            believedRowID: row, s35: .importNormally, bodyMatchesNoRow: false)
    }

    @Test func vaultOnlyImports() { #expect(decision(text: "changed", row: rowID) == .importNote) }
    @Test func estateOnlyAwaitsExport() { #expect(decision(text: "abc", row: otherID) == .awaitExport) }
    @Test func bothChangesConflict() { #expect(decision(text: "changed", row: otherID) == .conflict) }
    @Test func neitherChangeIsUnchanged() { #expect(decision(text: "abc", row: rowID) == .unchanged) }

    @Test func nonUUIDRowIDsCompareExactly() {
        let stamp = VaultExportManifestEntry(sha256: hash, drawerID: "row-A")
        #expect(ResidentRestartDecision.decide(stamp: stamp, manifestVersion: 2, vaultText: "abc",
            believedRowID: "row-A", s35: .importNormally, bodyMatchesNoRow: false) == .unchanged)
        #expect(ResidentRestartDecision.decide(stamp: stamp, manifestVersion: 2, vaultText: "abc",
            believedRowID: "row-a", s35: .importNormally, bodyMatchesNoRow: false) == .awaitExport)
    }

    private func drawer(_ id: String, lineage: UUID, state: State = .active, tombstoned: Bool = false) -> Drawer {
        Drawer(id: id, content: "body", parentNodeId: "room", addedBy: "test",
               filedAt: Date(timeIntervalSince1970: 0), embeddingModelID: "test",
               tombstonedAt: tombstoned ? Date(timeIntervalSince1970: 1) : nil,
               adjectiveBitmap: Int64(state.rawValue), lineageID: lineage)
    }

    @Test func stampLookupUsesStableKeyWithMarkdownExtension() {
        let lineage = UUID()
        let note = NoteIR(stableSourceKey: "folder/note", body: [Block(text: "body")])
        let manifest = VaultExportManifest(version: 2, exportedAt: "old", noteCount: 2, files: [
            "folder/note.md": .init(sha256: hash, drawerID: rowID),
            "folder/note": .init(sha256: hash, drawerID: otherID)
        ])
        #expect(ResidentRestartDecision.decide(for: note, lineage: lineage, vaultText: "abc",
            manifest: manifest, drawers: [drawer(rowID, lineage: lineage)]) == .unchanged)
    }

    @Test func believedRowSkipsIneligibleRows() {
        let lineage = UUID()
        let rows = [drawer("other", lineage: UUID()),
                    drawer("deleted-date", lineage: lineage, tombstoned: true),
                    drawer("deleted-state", lineage: lineage, state: .tombstoned),
                    drawer("superseded", lineage: lineage, state: .superseded),
                    drawer("believed", lineage: lineage)]
        #expect(ResidentRestartDecision.believedRow(of: lineage, in: rows)?.id == "believed")
        #expect(ResidentRestartDecision.believedRow(of: lineage, in: Array(rows.dropLast())) == nil)
    }

    @Test func noLineageRowsImportsNormally() {
        let note = NoteIR(stableSourceKey: "note", body: [Block(text: "body")])
        #expect(ResidentRestartDecision.decide(for: note, lineage: UUID(), vaultText: "abc",
            manifest: nil, drawers: []) == .importNote)
    }
}
