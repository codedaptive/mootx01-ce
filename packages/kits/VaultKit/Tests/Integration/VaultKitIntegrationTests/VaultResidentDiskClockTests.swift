import Testing
import Foundation
@testable import VaultKit

// Resident start and clock on a real temp vault: a cancelled queued start, and records stamped by the injected clock.

private actor StartupPause {
    private var held = false
    private var continuation: CheckedContinuation<Void, Never>?

    func hold() async {
        held = true
        await withCheckedContinuation { continuation = $0 }
    }

    func waitUntilHeld() async {
        while !held { await Task.yield() }
    }

    func release() {
        continuation?.resume()
        continuation = nil
    }
}

extension VaultResidentDiskTests {

    // MARK: - Cancelled start and the resident clock

    @Test func cancelledQueuedStartAllowsLaterStartupResync() async throws {
        let vault = makeTempVault()
        defer { try? FileManager.default.removeItem(at: vault) }
        let (kit, handle) = try await openResidentTestEstate(ownerPrefix: "resident-tests")
        let service = VaultResidentService(kit: kit, handle: handle, vaultURL: vault,
                                           pollIntervalSeconds: 3600, estatePollSeconds: 3600, now: { Self.residentNow })
        let pause = StartupPause()
        await service.setImportHook { stage in
            if stage == .beforeLineageLookup { await pause.hold() }
        }
        let first = Task { try await service.start() }
        await pause.waitUntilHeld()
        await service.stop()
        let cancelled = Task { try await service.start() }
        while await service.waitingCycleCount == 0 { await Task.yield() }
        cancelled.cancel()
        await service.setImportHook(nil)
        await pause.release()
        try await first.value
        try await cancelled.value

        let body = "# Pending startup note\nMust be imported after cancellation."
        try body.write(to: vault.appendingPathComponent("pending.md"), atomically: true, encoding: .utf8)
        try await service.start()
        let rows = try await kit.drawers(in: handle, carryingLineages: [
            DrawerMapping.lineageID(forStableSourceKey: "pending")
        ])
        #expect(rows.contains { $0.content == body })
        await service.stop()
    }

    @Test func residentClockStampsBlockedDeletion() async throws {
        let vault = makeTempVault()
        defer { try? FileManager.default.removeItem(at: vault) }
        let fixed = Date(timeIntervalSince1970: 1_700_000_000)
        let note = vault.appendingPathComponent("delete.md")
        try "# Delete\nKeep the estate copy.".write(to: note, atomically: true, encoding: .utf8)
        let (kit, handle) = try await openResidentTestEstate(ownerPrefix: "resident-tests")
        let service = VaultResidentService(kit: kit, handle: handle, vaultURL: vault,
                                           pollIntervalSeconds: 3600, estatePollSeconds: 3600, now: { fixed })
        try await service.start()
        try FileManager.default.removeItem(at: note)
        await service.checkVaultNow()
        let record = try #require(await service.blockedDeletions.first)
        #expect(record.detectedAt == fixed)
        await service.stop()
    }

    @Test func residentClockStampsBlockedImport() async throws {
        let vault = makeTempVault()
        defer { try? FileManager.default.removeItem(at: vault) }
        let fixed = Date(timeIntervalSince1970: 1_700_000_000)
        try "---\nexportability: private\n---\n# Rejected".write(
            to: vault.appendingPathComponent("rejected.md"), atomically: true, encoding: .utf8)
        let (kit, handle) = try await openResidentTestEstate(ownerPrefix: "resident-tests")
        let service = VaultResidentService(kit: kit, handle: handle, vaultURL: vault,
                                           pollIntervalSeconds: 3600, estatePollSeconds: 3600, now: { fixed })
        try await service.start()
        let record = try #require(await service.blockedImports.first)
        #expect(record.detectedAt == fixed)
        await service.stop()
    }

    @Test func residentClockStampsConflict() async throws {
        let vault = makeTempVault()
        defer { try? FileManager.default.removeItem(at: vault) }
        let fixed = Date(timeIntervalSince1970: 1_700_000_000)
        let (kit, handle) = try await openResidentTestEstate(ownerPrefix: "resident-tests")
        let service = VaultResidentService(kit: kit, handle: handle, vaultURL: vault,
                                           pollIntervalSeconds: 3600, estatePollSeconds: 3600, now: { fixed })
        try await service.start()
        let (lineageID, noteURL) = try await seedAndExportGate(kit, handle, service, vault: vault)
        try editVaultGateBody(noteURL, to: Self.gateVaultEdit)
        _ = try await captureGateDrawer(kit, handle, body: Self.gateEstateEdit, lineageID: lineageID,
                                        now: Date(timeIntervalSince1970: 1_750_000_001))
        await service.checkVaultNow()
        let record = try #require(await service.pendingConflicts.first)
        #expect(record.detectedAt == fixed)
        await service.stop()
    }

    @Test func residentClockStampsExportReceipt() async throws {
        let vault = makeTempVault()
        defer { try? FileManager.default.removeItem(at: vault) }
        let fixed = Date(timeIntervalSince1970: 1_700_000_000)
        let (kit, handle) = try await openResidentTestEstate(ownerPrefix: "resident-tests")
        let service = VaultResidentService(kit: kit, handle: handle, vaultURL: vault,
                                           pollIntervalSeconds: 3600, estatePollSeconds: 3600, now: { fixed })
        try await service.start()
        let receipts = try await kit.readDiaryEntries(in: handle, agentName: VaultBridge.receiptAgentName, now: fixed)
        let receipt = try #require(receipts.first { $0.entry.contains(#""operation":"vault-export""#) })
        #expect(receipt.filedAt == fixed)
        #expect(receipt.entry.contains(#""occurredAt":"2023-11-14T22:13:20.000Z""#))
        await service.stop()
    }
}
