import Testing
import Foundation
import CorpusKit
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
@testable import VaultKit

@Suite("Import tails end with the fact pass")
struct ImportTailFactPassTests: ImportTailFactPassEstate {
    @Test("a vault import pays owed facts")
    func vaultImportPaysOwedFacts() async throws {
        let (kit, handle) = try await estateWithAnOwedFact()
        defer { Task { try? await kit.close(handle) } }
        let vault = FileManager.default.temporaryDirectory
            .appendingPathComponent("vaultkit-fact-pass-\(UUID().uuidString)")
        defer { try? FileManager.default.removeItem(at: vault) }
        let note = vault.appendingPathComponent("Notes/Alpha.md")
        try FileManager.default.createDirectory(at: note.deletingLastPathComponent(),
                                                withIntermediateDirectories: true)
        try "---\nroom: research\n---\nThe alpha project notes.\n".write(to: note, atomically: true, encoding: .utf8)

        let report = try await VaultBridge(kit: kit).importVault(at: vault, into: handle, now: Self.now)

        #expect(report.drawersWritten == 1)
        #expect(report.drawersUpdated == 0)
        #expect(try await factLanePending(kit, handle) == 0, "the import tail paid the owed fact")
    }

    @Test("reconcile apply leaves owed facts unpaid")
    func reconcileApplyLeavesOwedFactsUnpaid() async throws {
        let (kit, handle) = try await estateWithAnOwedFact()
        defer { Task { try? await kit.close(handle) } }
        let vault = FileManager.default.temporaryDirectory
            .appendingPathComponent("vaultkit-reconcile-fact-pass-\(UUID().uuidString)")
        defer { try? FileManager.default.removeItem(at: vault) }
        let note = vault.appendingPathComponent("Notes/Alpha.md")
        try FileManager.default.createDirectory(at: note.deletingLastPathComponent(),
                                                withIntermediateDirectories: true)
        try "---\nroom: research\n---\nThe alpha project notes.\n".write(to: note, atomically: true, encoding: .utf8)

        let (report, _) = try await VaultBridge(kit: kit).importVaultReconciling(
            at: vault, allPaths: ["Notes/Alpha.md"], candidatePaths: [], into: handle,
            now: Self.now, mode: .foreground)

        #expect(report.drawersWritten == 1)
        #expect(try await factLanePending(kit, handle) == 1)
    }

    @Test("an unchanged reimport still pays owed facts")
    func anUnchangedReimportStillPaysOwedFacts() async throws {
        let (kit, handle, storage) = try await estateWithAnOwedFactAndStorage()
        defer { Task { try? await kit.close(handle) } }
        let vault = FileManager.default.temporaryDirectory
            .appendingPathComponent("vaultkit-fact-pass-\(UUID().uuidString)")
        defer { try? FileManager.default.removeItem(at: vault) }
        let note = vault.appendingPathComponent("Notes/Alpha.md")
        try FileManager.default.createDirectory(at: note.deletingLastPathComponent(),
                                                withIntermediateDirectories: true)
        try "---\nroom: research\n---\nThe alpha project notes.\n".write(to: note, atomically: true, encoding: .utf8)
        let first = try await VaultBridge(kit: kit).importVault(at: vault, into: handle, now: Self.now)
        #expect(first.drawersWritten == 1)
        try await DrawerStore(storage: storage, now: Self.now).addKGFact(KGFact(
            id: "fact-owed-2", subject: "gamma", predicate: "is", object: "delta",
            sourceDrawerID: "", filedAt: Self.now))
        try #require(try await factLanePending(kit, handle) == 1, "the store-filed fact is owed")

        let reimport = try await VaultBridge(kit: kit).importVault(at: vault, into: handle, now: Self.now)

        #expect(reimport.drawersSkippedUnchanged == 1)
        #expect(reimport.drawersWritten == 0)
        #expect(reimport.drawersUpdated == 0)
        #expect(reimport.itemsSkipped == 0)
        #expect(try await factLanePending(kit, handle) == 0, "the unchanged reimport paid the owed fact")
    }
}
