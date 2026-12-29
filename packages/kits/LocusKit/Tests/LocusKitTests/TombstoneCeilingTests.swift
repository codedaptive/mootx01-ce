// TombstoneCeilingTests.swift
// The TombstoneCeilingTests suite and its shared helpers. The expungeGated tests are in
// TombstoneCeilingTests+SensitivityUnlock.swift and TombstoneCeilingTests+ExportableOnly.swift, the
// Drawer.adjectiveSensitivityReadUp test in TombstoneCeilingTests+AdjectiveSensitivityReadUp.swift.
//
// The tombstone checks the caller's unlock itself (LOCUSKIT_SPEC § B-8c).
// Inside the transaction that writes the
// tombstone, `expungeGated` reads each record's stored tier, read up: an
// off-tier raw counts as the next tier above it. A record above the unlock is
// skipped and counted in `ExpungeOutcome.skippedAboveUnlock`; it is never
// named and never an error. Under the exportable-only posture a record that is
// not public is skipped the same way and counted in `skippedNotExportable`.

import Foundation
import Testing
import PersistenceKit
import SubstrateTypes
@testable import LocusKit

@Suite("Tombstone checks the caller's unlock inside its transaction", .scratchDirectory)
struct TombstoneCeilingTests {

    let now = Date(timeIntervalSince1970: 1_790_000_000)

    func drawer(_ content: String, adjective: Int64 = 0, lineage: UUID = UUID()) -> Drawer {
        Drawer(id: UUID().uuidString, content: content, parentNodeId: "test-parent", addedBy: "test-agent",
               filedAt: now, embeddingModelID: "minilm-v6", adjectiveBitmap: adjective, lineageID: lineage)
    }

    func overwrite(_ storage: any Storage, _ id: String, _ values: [String: TypedValue]) async throws {
        _ = try await storage.rowStore.update(table: "drawers", values: values,
            where: .eq(Column(table: "drawers", name: "id"), .text(id)))
    }

    func row(_ storage: any Storage, _ id: String) async throws -> StorageRow {
        try #require(try await storage.rowStore.query(table: "drawers",
            where: .eq(Column(table: "drawers", name: "id"), .text(id))).first, "\(id): no row")
    }
}
