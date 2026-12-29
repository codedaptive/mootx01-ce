import Foundation
import Testing
import LocusKit
import GeniusLocusKit
@testable import VaultKit
import VaultKitTestSupport

private func startupWindowCapture(
    _ kit: GeniusLocusKit, _ handle: EstateHandle, body: String, lineage: UUID? = nil, time: Date
) async throws -> Drawer {
    try await kit.capture(handle, CaptureFrame(
        content: body, channel: .typed, room: "conflicts", latticeAnchor: LatticeAnchor(udcCode: "000"),
        addedBy: "startup-window", embeddingModelID: "test-v1", lineageID: lineage,
        exportability: .public_, wing: "gate"), now: time)
}

private func startupWindowSetup() async throws -> (MemoryResidentVaultFiles, GeniusLocusKit, EstateHandle, VaultResidentService, Drawer, URL) {
    let files = MemoryResidentVaultFiles()
    let (kit, handle) = try await openResidentTestEstate(ownerPrefix: "startup-window")
    let seed = try await startupWindowCapture(kit, handle, body: "# Stamp note\nOriginal body.",
                                               time: Date(timeIntervalSince1970: 1_750_000_000))
    let service = VaultResidentService(
        kit: kit, handle: handle, files: files, pollIntervalSeconds: 3600, estatePollSeconds: 3600,
        now: { Date(timeIntervalSince1970: 1_750_000_000) })
    try await service.start()
    let path = "gate/conflicts/\(DrawerMapping.slug(from: "# Stamp note\nOriginal body.", id: seed.lineageID)).md"
    let url = files.vaultURL.appendingPathComponent(path)
    try #require(try files.read(url).contains("# Stamp note\nOriginal body."))
    await service.stop()
    return (files, kit, handle, service, seed, url)
}

private func editVaultAtStartupImport(_ service: VaultResidentService, files: MemoryResidentVaultFiles, url: URL) async throws {
    let edited = try files.read(url).replacingOccurrences(of: "Original body.", with: "Vault edit.")
    let marker = files.vaultURL.appendingPathComponent(".startup-window-edited")
    await service.setImportHook { stage in
        if stage == .beforeImport && !files.exists(marker) {
            files.write("done", to: marker)
            files.write(edited, to: url)
        }
    }
}

@Suite("Vault resident startup window")
struct VaultResidentStartupWindowTests {
    @Test func importsNoteCreatedDuringStartupImport() async throws {
        let files = MemoryResidentVaultFiles()
        files.write("# Seed note\nStartup import work.", to: files.vaultURL.appendingPathComponent("seed.md"))
        let (kit, handle) = try await openResidentTestEstate(ownerPrefix: "startup-window")
        let service = VaultResidentService(
            kit: kit, handle: handle, files: files,
            pollIntervalSeconds: 3600, estatePollSeconds: 3600,
            now: { Date(timeIntervalSince1970: 1_750_000_000) }
        )
        let newURL = files.vaultURL.appendingPathComponent("startup-window.md")
        await service.setImportHook { stage in
            if stage == .beforeImport && !files.exists(newURL) {
                files.write("# Startup window note\nCreated during startup import.", to: newURL)
            }
        }

        try await service.start()
        let drawers = try await kit.drawers(in: handle, carryingLineages: [
            DrawerMapping.lineageID(forStableSourceKey: "startup-window")
        ])
        #expect(drawers.map(\.content) == ["# Startup window note\nCreated during startup import."])
        await service.stop()
    }

    @Test func startupExportRecordsConflictForEditInStartupWindow() async throws {
        let (files, kit, handle, service, seed, url) = try await startupWindowSetup()
        _ = try await startupWindowCapture(kit, handle, body: "# Stamp note\nEstate edit.",
                                           lineage: seed.lineageID, time: Date(timeIntervalSince1970: 1_750_000_001))
        try await editVaultAtStartupImport(service, files: files, url: url)
        try await service.start()

        let conflicts = await service.pendingConflicts
        #expect(conflicts.count == 1)
        #expect(conflicts.first?.lineageID == seed.lineageID)
        #expect(conflicts.first?.vaultPath == files.relativePath(url))
        let believed = try await kit.drawers(in: handle, carryingLineages: [seed.lineageID]).filter(\.isCurrentlyBelieved)
        #expect(believed.map(\.content) == ["# Stamp note\nEstate edit."])
        #expect(try files.read(url).contains("Estate edit."))
        #expect(try !files.read(url).contains("Vault edit."))
        await service.stop()
    }

    @Test func startupImportsVaultEditMadeInStartupWindow() async throws {
        let (files, kit, handle, service, seed, url) = try await startupWindowSetup()
        try await editVaultAtStartupImport(service, files: files, url: url)
        try await service.start()

        let believed = try await kit.drawers(in: handle, carryingLineages: [seed.lineageID]).filter(\.isCurrentlyBelieved)
        #expect(believed.map(\.content) == ["# Stamp note\nVault edit."])
        #expect(try files.read(url).contains("Vault edit."))
        #expect(await service.pendingConflicts.isEmpty)
        await service.stop()
    }
}
