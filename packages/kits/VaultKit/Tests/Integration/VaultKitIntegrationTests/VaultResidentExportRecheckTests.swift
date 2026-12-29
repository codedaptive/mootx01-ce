// Four distinct startup and poll interleavings share one in-memory estate fixture.
import Foundation
import Testing
import LocusKit
import GeniusLocusKit
@testable import VaultKit
import VaultKitTestSupport

@Suite("Resident export write recheck")
struct VaultResidentExportRecheckTests {
    @Test func pollExportSkipsVaultOnlyEditAfterDrainRead() async throws {
        let f = try await RecheckFixture.make()
        let path = f.files.relativePath(f.targetURL)
        let stamp = try #require(try f.files.readManifest()?.files[path])
        f.files.write(f.triggerEdit, to: f.triggerURL)
        _ = try await recheckCapture(f.kit, f.handle, body: "# Unchanged\nEstate edit.", lineage: f.unchanged.lineageID,
                                     time: Date(timeIntervalSince1970: 1_750_000_001))
        let marker = f.files.vaultURL.appendingPathComponent(".poll-hook")
        await f.service.setImportHook { stage in
            if stage == .beforeImport && !f.files.exists(marker) {
                f.files.write("done", to: marker)
                f.files.write(f.vaultEdit, to: f.targetURL)
            }
        }
        let report = await f.service.exportEstateNow()
        #expect(try f.files.read(f.targetURL) == f.vaultEdit)
        #expect(try f.files.read(f.unchangedURL).contains("# Unchanged\nEstate edit."))
        #expect(report.syncCount == 2)
        #expect(try f.files.readManifest()?.files[path] == stamp)
        await f.service.checkVaultNow()
        #expect(try await f.believed() == ["# Target\nVault edit."])
        #expect(await f.service.pendingConflicts.isEmpty)
        await f.service.stop()
    }

    @Test func pollExportSkipsBothSidesEditAfterDrainRead() async throws {
        let f = try await RecheckFixture.make()
        f.files.write(f.triggerEdit, to: f.triggerURL)
        _ = try await recheckCapture(f.kit, f.handle, body: "# Unchanged\nEstate edit.", lineage: f.unchanged.lineageID,
                                     time: Date(timeIntervalSince1970: 1_750_000_001))
        let marker = f.files.vaultURL.appendingPathComponent(".poll-hook")
        await f.service.setImportHook { stage in
            if stage == .beforeImport && !f.files.exists(marker) {
                f.files.write("done", to: marker)
                f.files.write(f.vaultEdit, to: f.targetURL)
                _ = try? await recheckCapture(f.kit, f.handle, body: "# Target\nEstate edit.", lineage: f.target.lineageID,
                                              time: Date(timeIntervalSince1970: 1_750_000_002))
            }
        }
        await f.service.exportEstateNow()
        #expect(try f.files.read(f.targetURL) == f.vaultEdit)
        await f.service.checkVaultNow()
        let conflicts = await f.service.pendingConflicts
        #expect(conflicts.count == 1)
        #expect(conflicts.first?.lineageID == f.target.lineageID)
        #expect(conflicts.first?.vaultPath == f.files.relativePath(f.targetURL))
        #expect(try await f.believed() == ["# Target\nEstate edit."])
        #expect(try f.files.read(f.targetURL).contains("# Target\nEstate edit."))
        await f.service.stop()
    }

    @Test func startupExportSkipsVaultOnlyEditAfterDrainRead() async throws {
        let f = try await RecheckFixture.make()
        await f.service.stop()
        let marker = f.files.vaultURL.appendingPathComponent(".startup-hook")
        let second = f.files.vaultURL.appendingPathComponent(".startup-hook-second")
        await f.service.setImportHook { stage in
            guard stage == .beforeImport else { return }
            if !f.files.exists(marker) {
                f.files.write("done", to: marker)
                f.files.write(f.triggerEdit, to: f.triggerURL)
            } else if !f.files.exists(second) {
                f.files.write("done", to: second)
                f.files.write(f.vaultEdit, to: f.targetURL)
            }
        }
        try await f.service.start()
        #expect(try f.files.read(f.targetURL) == f.vaultEdit)
        await f.service.checkVaultNow()
        #expect(try await f.believed() == ["# Target\nVault edit."])
        #expect(await f.service.pendingConflicts.isEmpty)
        await f.service.stop()
    }

    @Test func startupExportSkipsBothSidesEditAfterDrainRead() async throws {
        let f = try await RecheckFixture.make()
        await f.service.stop()
        _ = try await recheckCapture(f.kit, f.handle, body: "# Target\nEstate edit.", lineage: f.target.lineageID,
                                     time: Date(timeIntervalSince1970: 1_750_000_001))
        let marker = f.files.vaultURL.appendingPathComponent(".startup-hook")
        let second = f.files.vaultURL.appendingPathComponent(".startup-hook-second")
        await f.service.setImportHook { stage in
            guard stage == .beforeImport else { return }
            if !f.files.exists(marker) {
                f.files.write("done", to: marker)
                f.files.write(f.triggerEdit, to: f.triggerURL)
            } else if !f.files.exists(second) {
                f.files.write("done", to: second)
                f.files.write(f.vaultEdit, to: f.targetURL)
            }
        }
        try await f.service.start()
        #expect(try f.files.read(f.targetURL) == f.vaultEdit)
        await f.service.checkVaultNow()
        let conflicts = await f.service.pendingConflicts
        #expect(conflicts.count == 1)
        #expect(conflicts.first?.lineageID == f.target.lineageID)
        #expect(conflicts.first?.vaultPath == f.files.relativePath(f.targetURL))
        #expect(try await f.believed() == ["# Target\nEstate edit."])
        #expect(try f.files.read(f.targetURL).contains("# Target\nEstate edit."))
        await f.service.stop()
    }
}
