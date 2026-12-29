import Testing
import Foundation
import LocusKit
import GeniusLocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import VaultKit

// Shared setup for the PrivacyTierAndReceiptTests suite: the estate, vault and tier-corpus
// fixtures, the refused-update vector helpers and the fact-tier export check. Past 150 lines:
// it holds every fixture of the suite's five test files, which share one setup file.

extension PrivacyTierAndReceiptTests {

    // MARK: - Fixtures

    /// Fixed operation instant so receipt assertions are deterministic.
    static let fixedNow = Date(timeIntervalSince1970: 1_765_000_000)

    func openEstate() async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "vk-tier-tests")
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Self.fixedNow)
        let handle = try await kit.open(storage: storage, owner: owner, now: Self.fixedNow)
        return (kit, handle)
    }

    func makeTempVault() -> URL {
        FileManager.default.temporaryDirectory
            .appendingPathComponent("vaultkit-tier-\(UUID().uuidString)", isDirectory: true)
    }

    /// Capture the shared four-drawer tier corpus: one drawer per
    /// sensitivity value, identical content strings in both ports.
    func captureTierCorpus(_ kit: GeniusLocusKit, _ handle: EstateHandle) async throws {
        let tiers: [(String, AdjectiveSensitivity)] = [
            ("normal note", .normal),
            ("elevated note", .elevated),
            ("restricted note", .restricted),
            ("secret note", .secret),
        ]
        for (index, (content, sensitivity)) in tiers.enumerated() {
            _ = try await kit.capture(handle, CaptureFrame(
                content: content,
                channel: .typed,
                room: "tiers",
                latticeAnchor: LatticeAnchor(udcCode: "000"),
                addedBy: "tier-tests",
                embeddingModelID: "test-v1",
                sensitivity: sensitivity
            ), now: Self.fixedNow.addingTimeInterval(Double(index)))
        }
    }

    /// All `.md` file contents under a vault, concatenated.
    func allMarkdown(in vaultURL: URL) -> String {
        var out = ""
        guard let enumerator = FileManager.default.enumerator(
            at: vaultURL,
            includingPropertiesForKeys: [.isRegularFileKey],
            options: [.skipsHiddenFiles]
        ) else { return out }
        while let next = enumerator.nextObject() as? URL {
            if next.pathExtension == "md", let text = try? String(contentsOf: next, encoding: .utf8) {
                out += text + "\n"
            }
        }
        return out
    }

    func write(_ text: String, to url: URL) throws {
        try FileManager.default.createDirectory(
            at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
        try text.write(to: url, atomically: true, encoding: .utf8)
    }

    /// The instant of the second import. Distinct from `fixedNow`, so the two receipts file at
    /// different times and the test picks out the second by `filedAt`.
    static let secondImportNow = Date(timeIntervalSince1970: 1_765_003_600)

    /// Like `openEstate`, but keeps the storage handle. The pending-head fixture writes the
    /// belief-state bits into the row store, because no public verb sets `pending`.
    func openEstateKeepingStorage() async throws -> (GeniusLocusKit, EstateHandle, InMemoryStorage) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "vk-tier-tests")
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Self.fixedNow)
        let handle = try await kit.open(storage: storage, owner: owner, now: Self.fixedNow)
        return (kit, handle, storage)
    }

    /// Writes `research/arrival.md` with the given body. The frontmatter and path do not change
    /// between calls, so every call maps to the same lineage and a later import updates it.
    func writeArrival(body: String, in vault: URL) throws {
        try write(
            """
            ---
            room: research
            ---
            \(body)
            """,
            to: vault.appendingPathComponent("research/arrival.md"))
    }

    /// Import 1 files the arrival note as "v1". The drawer's head is then set to Pending: bits 0-5
    /// of `adjectiveBitmap` take `State.pending` and the other bits are kept. The state is read
    /// back before returning, so the refusal is only asserted once the fixture took effect.
    /// Returns the arrival lineage.
    func importArrivalThenPendHead(
        kit: GeniusLocusKit, handle: EstateHandle, storage: InMemoryStorage, vault: URL
    ) async throws -> UUID {
        try writeArrival(body: "v1", in: vault)
        let bridge = VaultBridge(kit: kit, mapping: DrawerMapping())
        let first = try await bridge.importVault(at: vault, into: handle, now: Self.fixedNow)
        #expect(first.drawersWritten == 1)

        let before = try await kit.allDrawers(in: handle)
        let arrival = try #require(before.first)
        let bitmap = (arrival.adjectiveBitmap & ~Int64(63)) | Int64(State.pending.rawValue)
        _ = try await storage.rowStore.update(
            table: "drawers",
            values: ["adjectiveBitmap": .bitmap(bitmap)],
            where: .eq(Column(table: "drawers", name: "id"), .text(arrival.id)))

        let after = try await kit.allDrawers(in: handle)
        let reread = try #require(after.first { $0.id == arrival.id })
        #expect((reread.adjectiveBitmap & 63) == Int64(State.pending.rawValue),
            "fixture: the arrival head must read back as pending")
        return arrival.lineageID
    }

    /// Import 2 at `secondImportNow`: the arrival note as "v2", plus a new `research/second.md`.
    /// Any throw from the import propagates to the calling test.
    func reimportWithSecondNote(
        kit: GeniusLocusKit, handle: EstateHandle, vault: URL
    ) async throws -> ImportReport {
        try writeArrival(body: "v2", in: vault)
        try write(
            """
            ---
            room: research
            ---
            fresh second note
            """,
            to: vault.appendingPathComponent("research/second.md"))
        let bridge = VaultBridge(kit: kit, mapping: DrawerMapping())
        return try await bridge.importVault(at: vault, into: handle, now: Self.secondImportNow)
    }

    func checkFactTiersOnExport(_ scope: VaultExportScope) async throws {
        let (kit, handle, storage) = try await openEstateKeepingStorage()
        func capture(_ content: String) async throws -> Drawer {
            try await kit.capture(handle, CaptureFrame(
                content: content, channel: .typed, room: "facttiers",
                latticeAnchor: LatticeAnchor(udcCode: "000"), addedBy: "test",
                embeddingModelID: "test-v1", sensitivity: .normal, exportability: .public_
            ), now: Self.fixedNow)
        }
        let tagDrawer = try await capture("fact tiers tag drawer")
        let controlDrawer = try await capture("fact tiers control kind")
        let restrictedDrawer = try await capture("fact tiers restricted kind")
        let secretDrawer = try await capture("fact tiers secret kind")
        let privateDrawer = try await capture("fact tiers private kind")

        if scope == .confirmed {
            for drawer in [tagDrawer, controlDrawer, restrictedDrawer, secretDrawer, privateDrawer] {
                _ = try await kit.mutate(handle, MutateFrame(rowID: drawer.id, kind: .confirm), now: Self.fixedNow)
            }
        }
        _ = try await kit.captureKGFact(handle, subject: "tag:ft-normal-public",
            predicate: "tagged", object: "true", sourceDrawerID: tagDrawer.id, now: Self.fixedNow)
        _ = try await kit.captureKGFact(handle, subject: "record:kind",
            predicate: "is", object: "ftcontrolkind", sourceDrawerID: controlDrawer.id, now: Self.fixedNow)

        // Active facts: normal/private, restricted/public, and secret/private respectively.
        let normalPrivate: Int64 = (0 << 6) | (0 << 12)
        let restrictedPublic: Int64 = (32 << 6) | (32 << 12)
        let secretPrivate: Int64 = (48 << 6) | (0 << 12)
        let filed: [(KGFact, AdjectiveSensitivity, AdjectiveExportability)] = [
            (KGFact(subject: "tag:ft-normal-private", predicate: "tagged", object: "true",
                sourceDrawerID: tagDrawer.id, adjectiveBitmap: normalPrivate, filedAt: Self.fixedNow), .normal, .private_),
            (KGFact(subject: "tag:ft-restricted", predicate: "tagged", object: "true",
                sourceDrawerID: tagDrawer.id, adjectiveBitmap: restrictedPublic, filedAt: Self.fixedNow), .restricted, .public_),
            (KGFact(subject: "tag:ft-secret", predicate: "tagged", object: "true",
                sourceDrawerID: tagDrawer.id, adjectiveBitmap: secretPrivate, filedAt: Self.fixedNow), .secret, .private_),
            (KGFact(subject: "record:kind", predicate: "is", object: "ftrestrictedkind",
                sourceDrawerID: restrictedDrawer.id, adjectiveBitmap: restrictedPublic, filedAt: Self.fixedNow), .restricted, .public_),
            (KGFact(subject: "record:kind", predicate: "is", object: "ftsecretkind",
                sourceDrawerID: secretDrawer.id, adjectiveBitmap: secretPrivate, filedAt: Self.fixedNow), .secret, .private_),
            (KGFact(subject: "record:kind", predicate: "is", object: "ftprivatekind",
                sourceDrawerID: privateDrawer.id, adjectiveBitmap: normalPrivate, filedAt: Self.fixedNow), .normal, .private_),
        ]
        let store = try await DrawerStore(storage: storage, now: Self.fixedNow)
        for (fact, _, _) in filed {
            try await store.addKGFact(fact)
        }
        let recalled = try await kit.recallKGFacts(handle)
        for (fact, sensitivity, exportability) in filed {
            let stored = try #require(recalled.first { $0.id == fact.id })
            try #require(stored.adjectiveSensitivity == sensitivity
                && stored.exportability == exportability && stored.sourceDrawerID == fact.sourceDrawerID)
        }

        let projection = try await DrawerMapping().export(kit: kit, handle: handle, now: Self.fixedNow, scope: scope)
        #expect(projection.notes.count == 5)
        let tagNote = try #require(projection.notes.first { $0.mootID == tagDrawer.lineageID })
        let controlNote = try #require(projection.notes.first { $0.mootID == controlDrawer.lineageID })
        let restrictedNote = try #require(projection.notes.first { $0.mootID == restrictedDrawer.lineageID })
        let secretNote = try #require(projection.notes.first { $0.mootID == secretDrawer.lineageID })
        let privateNote = try #require(projection.notes.first { $0.mootID == privateDrawer.lineageID })
        let expectedTags: [String]
        let expectedRestrictedKind: String
        let expectedPrivateKind: String
        switch scope {
        case .believed:
            expectedTags = ["ft-normal-private", "ft-normal-public"]
            expectedRestrictedKind = "note"
            expectedPrivateKind = "ftprivatekind"
        case .believedIncludingPrivate:
            expectedTags = ["ft-normal-private", "ft-normal-public", "ft-restricted"]
            expectedRestrictedKind = "ftrestrictedkind"
            expectedPrivateKind = "ftprivatekind"
        case .exportable:
            expectedTags = ["ft-normal-public"]
            expectedRestrictedKind = "note"
            expectedPrivateKind = "note"
        case .confirmed:
            expectedTags = ["ft-normal-private", "ft-normal-public"]
            expectedRestrictedKind = "note"
            expectedPrivateKind = "ftprivatekind"
        case .unconfirmed:
            expectedTags = ["ft-normal-private", "ft-normal-public"]
            expectedRestrictedKind = "note"
            expectedPrivateKind = "ftprivatekind"
        }
        #expect(tagNote.tags.sorted() == expectedTags)
        #expect(controlNote.kind == "ftcontrolkind")
        #expect(secretNote.kind == "note")
        #expect(restrictedNote.kind == expectedRestrictedKind)
        #expect(privateNote.kind == expectedPrivateKind)
    }
}
