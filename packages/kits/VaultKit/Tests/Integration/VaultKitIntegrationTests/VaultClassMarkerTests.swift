// VaultClassMarkerTests.swift
//
// The vault-class mark (LocusKit operational bit 30, rulings J2 A and V1 A):
//
//   import    — every drawer a vault import captures carries bit 30 and not
//               bit 18 (the reserved locked zone), a re-import (an update of
//               the same lineage) included, so the Jev gate's vault-class leg
//               holds (the gate's refusal of a vault-class drawer is
//               GeniusLocusKit JevJudgeDutyTests).
//   backfill  — drawers that match LocusKit's vault-import rule
//               (`VaultImportRule`: importedFile channel, any actor but the JSON
//               and palace importers', the note-supplied actor of a
//               moot-exported note included) gain bit 30 and no other bit; bit
//               18 is untouched on every drawer (ruling R2 A); a JSON-import
//               drawer, a palace-import drawer, an MCP-filed drawer and an
//               already-marked one are left alone; a second run changes
//               nothing.
//
// In-memory fixture estates driven through GeniusLocusKit.

import Foundation
import Testing
import LocusKit
import GeniusLocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import VaultKit

@Suite("Vault-class mark")
struct VaultClassMarkerTests {

    private let vaultClass = DrawerFeatureFlags.isVaultClass.rawValue
    private let lockedZone = DrawerFeatureFlags.isLockedZone.rawValue

    private func openEstate() async throws -> (GeniusLocusKit, EstateHandle, InMemoryStorage) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "vault-class-tests")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(
            storage: storage, owner: owner, now: Date(timeIntervalSince1970: 1_767_225_600))
        let handle = try await kit.open(storage: storage, owner: owner, now: Date(timeIntervalSince1970: 1_767_225_600))
        return (kit, handle, storage)
    }

    /// Every stored drawer row's `addedBy` and operational bitmap, read straight
    /// from the row store (the backfill writes there).
    private func storedBitmaps(_ storage: InMemoryStorage) async throws -> [(addedBy: String, bitmap: Int64)] {
        try await storage.rowStore.query(table: "drawers").compactMap { row in
            guard case .text(let addedBy)? = row["addedBy"] else { return nil }
            switch row["operationalBitmap"] {
            case .int(let value)?, .bitmap(let value)?: return (addedBy, value)
            default: return nil
            }
        }
    }

    @Test("every drawer a vault import captures carries the vault-class bit, a re-import included")
    func vaultImportMarks() async throws {
        let (kit, handle, storage) = try await openEstate()
        let vault = FileManager.default.temporaryDirectory.appendingPathComponent("vault-class-\(UUID().uuidString)")
        defer { try? FileManager.default.removeItem(at: vault) }
        let note = vault.appendingPathComponent("Notes/Alpha.md")
        try FileManager.default.createDirectory(at: note.deletingLastPathComponent(), withIntermediateDirectories: true)
        try "---\nroom: research\n---\nThe alpha project notes.\n".write(to: note, atomically: true, encoding: .utf8)
        let bridge = VaultBridge(kit: kit, mapping: DrawerMapping())
        _ = try await bridge.importVault(at: vault, into: handle, now: Date(timeIntervalSince1970: 1_790_000_000))

        let imported = try await kit.recall(
            handle, RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .full),
            now: Date(timeIntervalSince1970: 1_790_000_000))
        let drawer = try #require(imported.first)
        #expect(imported.count == 1)
        #expect(drawer.isVaultClass)
        #expect(!drawer.hasFeatureFlag(.isLockedZone), "bit 18 is the reserved locked zone, not the mark")
        #expect(drawer.addedBy == DrawerMapping.defaultAddedBy && drawer.captureChannel == .importedFile)

        // A re-import with changed text supersedes the drawer; the new one is marked too.
        try "---\nroom: research\n---\nThe alpha project notes, revised.\n".write(to: note, atomically: true, encoding: .utf8)
        _ = try await bridge.importVault(at: vault, into: handle, now: Date(timeIntervalSince1970: 1_790_000_100))
        let rows = try await storedBitmaps(storage)
        #expect(rows.count >= 2)
        #expect(rows.allSatisfy { $0.bitmap & vaultClass != 0 && $0.bitmap & lockedZone == 0 },
                "every vault-imported row: \(rows)")

        // The frame itself carries the bit whatever the note says.
        let plain = NoteIR(stableSourceKey: "Inbox/Plain", body: [Block(text: "text")], frontmatter: ["sensitivity": "normal"])
        let (frame, _) = DrawerMapping().makeCaptureFrame(for: plain, content: plain.flattenedBody)
        #expect(frame.featureFlags.contains(.isVaultClass))
        #expect(!frame.featureFlags.contains(.isLockedZone))
    }

    // Captures eight rule/bitmap fixtures through GLK, then checks both backfill passes.
    @Test("the backfill marks only drawers the vault-import rule matches, leaves bit 18; a second run changes nothing")
    func backfillMarksOnlyVaultImports() async throws {
        let (kit, handle, storage) = try await openEstate()
        func capture(_ content: String, channel: CaptureChannel, addedBy: String, flags: DrawerFeatureFlags = []) async throws {
            _ = try await kit.capture(handle, CaptureFrame(
                content: content, channel: channel, room: "fixtures",
                latticeAnchor: LatticeAnchor(udcCode: "000", wikidataQID: nil),
                addedBy: addedBy, embeddingModelID: "fixture-model", featureFlags: flags),
                mode: .regular, now: Date(timeIntervalSince1970: 1_790_000_000))
        }
        try await capture("an earlier vault note", channel: .importedFile, addedBy: DrawerMapping.defaultAddedBy)
        try await capture("an earlier note from a moot-exported vault", channel: .importedFile, addedBy: "claude")
        try await capture("a JSON-imported record", channel: .importedFile, addedBy: "jsonimportbridge-import")
        try await capture("a palace-imported drawer", channel: .importedFile, addedBy: "palacebridge-import")
        try await capture("filed by an agent", channel: .typed, addedBy: DrawerMapping.defaultAddedBy)
        try await capture("a vault note already marked", channel: .importedFile, addedBy: DrawerMapping.defaultAddedBy,
                          flags: [.isVaultClass, .hasLinks])
        // A vault note carrying bit 18: it gains bit 30 and keeps bit 18.
        try await capture("a vault note marked on bit 18", channel: .importedFile, addedBy: "vault-author",
                          flags: [.isLockedZone, .hasLinks])
        // A JSON record carrying bit 18: not vault import, so nothing changes.
        try await capture("a JSON record with bit 18", channel: .importedFile, addedBy: "jsonimportbridge-import",
                          flags: [.isLockedZone])
        let before = try await storedBitmaps(storage)
        #expect(before.contains { $0.addedBy == "vault-author" && $0.bitmap & lockedZone != 0 })

        #expect(try await VaultClassMarker.backfill(storage: storage) == 3)
        let after = try await storedBitmaps(storage)
        #expect(after.count == before.count)
        for (old, new) in zip(before, after) {
            let isVaultImport = VaultImportRule.matches(operationalBitmap: old.bitmap, addedBy: old.addedBy)
            // A vault import gains bit 30; every other bit (bit 18 included)
            // and every other drawer is unchanged.
            #expect(new.bitmap == (isVaultImport ? old.bitmap | vaultClass : old.bitmap), "\(old.addedBy)")
        }
        #expect(after.first { $0.addedBy == "vault-author" }?.bitmap
                == before.first { $0.addedBy == "vault-author" }.map { $0.bitmap | vaultClass },
                "bit 18 stays set")
        #expect(try await VaultClassMarker.backfill(storage: storage) == 0)
        let again = try await storedBitmaps(storage)
        #expect(again.map(\.bitmap) == after.map(\.bitmap))
    }
}
