import Foundation
import Testing
import LocusKit
import GeniusLocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import VaultKit
import VaultKitTestSupport

private final class PartialWriteResidentVaultFiles: ResidentVaultFiles, @unchecked Sendable {
    private let inner: MemoryResidentVaultFiles
    private let changedPath: String

    init(inner: MemoryResidentVaultFiles, changedPath: String) {
        self.inner = inner
        self.changedPath = changedPath
    }

    var vaultURL: URL { inner.vaultURL }
    func isDirectory() -> Bool { inner.isDirectory() }
    func markdownModificationDates() -> [String: Date] { inner.markdownModificationDates() }
    func notes(includingPaths: Set<String>?) throws -> [NoteIR] { try inner.notes(includingPaths: includingPaths) }
    func text(at relativePath: String) throws -> String { try inner.text(at: relativePath) }
    func readManifest() throws -> VaultExportManifest? { try inner.readManifest() }
    func mergeManifest(_ stamps: [String: VaultExportManifestEntry], stampedAt: Date) throws {
        try inner.mergeManifest(stamps, stampedAt: stampedAt)
    }
    func write(_ notes: [NoteIR], progress: VaultProgress?, withholding: Set<String>) throws {
        try inner.write(notes, progress: progress, withholding: withholding)
        let text = try inner.text(at: changedPath)
        inner.write(text + "\nChanged during write.", to: vaultURL.appendingPathComponent(changedPath))
        throw CocoaError(.fileWriteUnknown)
    }
}

@Suite("Resident restart stamps")
struct ResidentRestartStampTests {
    private let files = MemoryResidentVaultFiles()
    private let original = "# Stamp note\nOriginal body."
    private let vaultEdit = "Vault edit."
    private let estateEdit = "Estate edit."
    private let instant = Date(timeIntervalSince1970: 1_750_000_000)

    private func capture(_ kit: GeniusLocusKit, _ handle: EstateHandle, body: String,
                         lineage: UUID? = nil, exportability: AdjectiveExportability = .public_,
                         time: Date) async throws -> Drawer {
        try await kit.capture(handle, CaptureFrame(
            content: body, channel: .typed, room: "conflicts", latticeAnchor: LatticeAnchor(udcCode: "000"),
            addedBy: "stamp-tests", embeddingModelID: "test-v1", lineageID: lineage,
            exportability: exportability, wing: "gate"), now: time)
    }

    private func setup() async throws -> (GeniusLocusKit, EstateHandle, VaultResidentService, Drawer, URL) {
        let (kit, handle) = try await openResidentTestEstate(ownerPrefix: "stamp-tests")
        let seed = try await capture(kit, handle, body: original, time: instant)
        let service = VaultResidentService(kit: kit, handle: handle, files: files,
                                           pollIntervalSeconds: 3600, estatePollSeconds: 3600, now: { Date(timeIntervalSince1970: 1_750_000_000) })
        try await service.start()
        let path = "gate/conflicts/\(DrawerMapping.slug(from: original, id: seed.lineageID)).md"
        let url = files.vaultURL.appendingPathComponent(path)
        try #require(try files.read(url).contains(original))
        return (kit, handle, service, seed, url)
    }

    private func believed(_ kit: GeniusLocusKit, _ handle: EstateHandle, _ lineage: UUID) async throws -> [Drawer] {
        try await kit.drawers(in: handle, carryingLineages: [lineage]).filter(\.isCurrentlyBelieved)
    }

    private func changeVault(_ url: URL) throws {
        let text = try files.read(url)
        try #require(text.contains("Original body."))
        files.write(text.replacingOccurrences(of: "Original body.", with: vaultEdit), to: url)
    }

    private func changeEstate(_ kit: GeniusLocusKit, _ handle: EstateHandle, _ lineage: UUID,
                              exportability: AdjectiveExportability = .public_) async throws -> Drawer {
        try await capture(kit, handle, body: "# Stamp note\n" + estateEdit, lineage: lineage,
                          exportability: exportability, time: instant.addingTimeInterval(1))
    }

    private func manifestURL() -> URL { files.vaultURL.appendingPathComponent(VaultExportManifest.relativePath) }

    @Test func stampedVaultOnlyEditImports() async throws {
        let (kit, handle, service, seed, url) = try await setup()
        await service.stop()
        try changeVault(url)
        try await service.start()
        #expect(try await believed(kit, handle, seed.lineageID).map(\.content) == ["# Stamp note\nVault edit."])
        #expect(await service.pendingConflicts.isEmpty)
        #expect(await service.blockedImports.isEmpty)
        await service.stop()
    }

    @Test func stampedEstateOnlyEditExports() async throws {
        let (kit, handle, service, seed, url) = try await setup()
        await service.stop()
        let edit = try await changeEstate(kit, handle, seed.lineageID)
        try await service.start()
        #expect(try files.read(url).contains(estateEdit))
        #expect(try await believed(kit, handle, seed.lineageID).map(\.id) == [edit.id])
        #expect(await service.pendingConflicts.isEmpty)
        #expect(await service.blockedImports.isEmpty)
        await service.stop()
    }

    @Test func stamplessImportDoesNotHoldNextExport() async throws {
        let (kit, handle, service, seed, url) = try await setup()
        await service.stop()
        try files.remove(manifestURL())
        try changeVault(url)
        try await service.start()
        #expect(try await believed(kit, handle, seed.lineageID).map(\.content) == ["# Stamp note\nVault edit."])
        let records = await service.blockedImports
        #expect(records.count == 1)
        #expect(records.first?.vaultPath == files.relativePath(url))
        #expect(records.first?.reason == .importedWithoutStamp)
        #expect(await service.pendingConflicts.isEmpty)
        _ = try await changeEstate(kit, handle, seed.lineageID)
        await service.exportEstateNow()
        #expect(try files.read(url).contains(estateEdit))
        #expect(await service.blockedImports.count == 1)
        await service.stop()
    }

    @Test func rendererChangeAloneIsUnchanged() async throws {
        let (kit, handle, service, seed, url) = try await setup()
        await service.stop()
        let rendered = try files.read(url)
        let variant = rendered.replacingOccurrences(of: "---\n", with: "---\n\n", options: [], range: rendered.range(of: "---\n"))
        try #require(variant != rendered)
        files.write(variant, to: url)
        try files.mergeManifest([files.relativePath(url): VaultExportManifestEntry(
            sha256: VaultExportManifestEntry.sha256Hex(of: variant), drawerID: seed.id)], stampedAt: instant)
        try await service.start()
        #expect(try await believed(kit, handle, seed.lineageID).map(\.id) == [seed.id])
        #expect(await service.pendingConflicts.isEmpty)
        #expect(await service.blockedImports.isEmpty)
        await service.stop()
    }

    @Test func partialWriteStampsOnlyNotesThatReadBack() async throws {
        let (kit, handle) = try await openResidentTestEstate(ownerPrefix: "stamp-tests")
        let bodyA = "# Note A\nOriginal A."
        let bodyB = "# Note B\nOriginal B."
        let noteA = try await capture(kit, handle, body: bodyA, time: instant)
        let noteB = try await capture(kit, handle, body: bodyB, time: instant)
        let pathA = "gate/conflicts/\(DrawerMapping.slug(from: bodyA, id: noteA.lineageID)).md"
        let pathB = "gate/conflicts/\(DrawerMapping.slug(from: bodyB, id: noteB.lineageID)).md"
        let partialFiles = PartialWriteResidentVaultFiles(inner: files, changedPath: pathA)
        let service = VaultResidentService(kit: kit, handle: handle, files: partialFiles,
                                           pollIntervalSeconds: 3600, estatePollSeconds: 3600,
                                           now: { Date(timeIntervalSince1970: 1_750_000_000) })
        try await service.start()
        let manifest = try #require(try files.readManifest())
        let entryA = try #require(manifest.files[pathA])
        let entryB = try #require(manifest.files[pathB])
        #expect(entryA.drawerID == nil)
        #expect(entryB.drawerID == noteB.id)

        let urlA = files.vaultURL.appendingPathComponent(pathA)
        files.write(try files.read(urlA) + "\nLater vault edit.", to: urlA)
        _ = try await capture(kit, handle, body: "# Note A\nEstate edit.", lineage: noteA.lineageID,
                              time: instant.addingTimeInterval(1))
        await service.checkVaultNow()
        let imported = try #require(try await believed(kit, handle, noteA.lineageID).first)
        #expect(imported.content.contains("Later vault edit."))
        #expect(await service.pendingConflicts.isEmpty)
        await service.stop()
    }

    @Test func stampsAdvanceAfterExportAndImport() async throws {
        let (kit, handle, service, seed, url) = try await setup()
        let path = files.relativePath(url)
        let initial = try #require(try files.readManifest()?.files[path])
        #expect(initial.drawerID == seed.id)
        #expect(initial.sha256 == VaultExportManifestEntry.sha256Hex(of: try files.read(url)))
        try changeVault(url)
        let changed = try files.read(url)
        await service.checkVaultNow()
        let imported = try #require(try await believed(kit, handle, seed.lineageID).first)
        #expect(imported.content == "# Stamp note\nVault edit.")
        #expect(imported.id != seed.id)
        let stamp = try #require(try files.readManifest()?.files[path])
        #expect(stamp.sha256 == VaultExportManifestEntry.sha256Hex(of: changed))
        #expect(stamp.drawerID == imported.id)
        await service.stop()
    }

    @Test func fencedDoubleChangeRecordedOnceAcrossRestarts() async throws {
        let (kit, handle, service, seed, url) = try await setup()
        await service.stop()
        try changeVault(url)
        let edit = try await changeEstate(kit, handle, seed.lineageID, exportability: .private_)
        try await service.start()
        let conflicts = await service.pendingConflicts
        #expect(conflicts.count == 1)
        #expect(conflicts.first?.estateContent == "# Stamp note\nEstate edit.")
        #expect(try files.read(url).contains(vaultEdit))
        #expect(try await believed(kit, handle, seed.lineageID).map(\.id) == [edit.id])
        await service.stop()
        try await service.start()
        #expect(await service.pendingConflicts == conflicts)
        #expect(try files.read(url).contains(vaultEdit))
        await service.stop()
    }

    private func assertUnusableStamp(_ service: VaultResidentService, _ kit: GeniusLocusKit,
                                     _ handle: EstateHandle, _ seed: Drawer, _ url: URL) async throws {
        try changeVault(url)
        _ = try await changeEstate(kit, handle, seed.lineageID)
        try await service.start()
        #expect(try await believed(kit, handle, seed.lineageID).map(\.content) == ["# Stamp note\nVault edit."])
        let records = await service.blockedImports
        #expect(records.count == 1)
        #expect(records.first?.vaultPath == files.relativePath(url))
        #expect(records.first?.reason == .importedWithoutStamp)
        #expect(await service.pendingConflicts.isEmpty)
        await service.stop()
    }

    @Test func futureManifestVersionIsStampless() async throws {
        let (kit, handle, service, seed, url) = try await setup()
        await service.stop()
        var manifest = try #require(try files.readManifest())
        manifest.version = 3
        files.write(String(decoding: manifest.encoded(), as: UTF8.self), to: manifestURL())
        try await assertUnusableStamp(service, kit, handle, seed, url)
    }

    @Test func preclearedStampIsStamplessAfterCrash() async throws {
        let (kit, handle, service, seed, url) = try await setup()
        await service.stop()
        let path = files.relativePath(url)
        let stamp = try #require(try files.readManifest()?.files[path])
        try files.mergeManifest([path: VaultExportManifestEntry(sha256: stamp.sha256, drawerID: nil)], stampedAt: instant)
        try await assertUnusableStamp(service, kit, handle, seed, url)
    }

    @Test func serviceScreenRejectionHasScreenRejectedReason() async throws {
        let (kit, handle, service, _, _) = try await setup()
        let url = files.vaultURL.appendingPathComponent("protected.md")
        files.write("---\nexportability: private\n---\n# Protected\nPrivate body.", to: url)
        await service.checkVaultNow()
        let records = await service.blockedImports
        #expect(records.count == 1)
        #expect(records.first?.vaultPath == "protected.md")
        #expect(records.first?.reason == .screenRejected)
        #expect(try await kit.drawers(in: handle, carryingLineages: [DrawerMapping.lineageID(forStableSourceKey: "protected")]).isEmpty)
        await service.stop()
    }
}
