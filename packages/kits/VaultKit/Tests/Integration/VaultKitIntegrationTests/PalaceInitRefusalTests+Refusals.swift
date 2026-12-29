import Testing
import Foundation
import SQLite3
import LocusKit
import GeniusLocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
@testable import EstateEncryption
@testable import VaultKit

extension PalaceInitRefusalTests {
    // MARK: - PalaceBridge chroma read (PalaceBridge+ImportPalace.swift, the chroma open)

    @Test("a refused chroma open reaches importPalace as the typed init refusal, with unchanged estate counts")
    func chromaOpenRefusalReachesImportPalace() async throws {
        let (kit, handle) = try await openEstate()
        let palace = try makeChromaPalace()
        defer { try? FileManager.default.removeItem(at: palace) }
        let bridge = PalaceBridge(kit: kit)
        let before = try await estateCounts(kit, handle)

        let seam = EstateEncryptionMigrator.SQLiteInitializeOverride { refusalRC }
        let thrown = await EstateEncryptionMigrator.$sqliteInitializeOverride.withValue(seam) {
            await errorThrown {
                try await bridge.importPalace(at: palace, into: handle, now: PalaceImportTestSupport.fixedNow)
            }
        }

        try expectInitRefusal(thrown, seam: seam)
        let after = try await estateCounts(kit, handle)
        #expect(after == before, "a refused chroma import changed the observed estate counts: \(before) -> \(after)")
    }

    @Test("the same chroma palace imports both rows with no seam installed")
    func chromaPalaceImportsWithoutTheSeam() async throws {
        let (kit, handle) = try await openEstate()
        let palace = try makeChromaPalace()
        defer { try? FileManager.default.removeItem(at: palace) }

        let report = try await PalaceBridge(kit: kit).importPalace(
            at: palace, into: handle, now: PalaceImportTestSupport.fixedNow)

        #expect(report.drawersWritten == Self.chromaRows.count)
        let after = try await estateCounts(kit, handle)
        #expect(after.drawers == Self.chromaRows.count)
        #expect(after.receipts == 1, "a successful import must write one observable VaultKit receipt")
    }

    // MARK: - PalaceBridge knowledge-graph read (PalaceBridge+ImportPalace.swift, the KG open)

    @Test("a refused knowledge-graph open reaches importPalace as the typed init refusal, with unchanged estate counts")
    func kgOpenRefusalReachesImportPalace() async throws {
        let (kit, handle) = try await openEstate()
        let palace = try makeKGPalace()
        defer { try? FileManager.default.removeItem(at: palace) }
        let bridge = PalaceBridge(kit: kit)
        let before = try await estateCounts(kit, handle)

        let seam = EstateEncryptionMigrator.SQLiteInitializeOverride { refusalRC }
        let thrown = await EstateEncryptionMigrator.$sqliteInitializeOverride.withValue(seam) {
            await errorThrown {
                try await bridge.importPalace(at: palace, into: handle, now: PalaceImportTestSupport.fixedNow)
            }
        }

        try expectInitRefusal(thrown, seam: seam)
        let after = try await estateCounts(kit, handle)
        #expect(after == before, "a refused KG import changed the observed estate counts: \(before) -> \(after)")
    }

    @Test("the same knowledge-graph palace imports one drawer and one fact with no seam installed")
    func kgPalaceImportsWithoutTheSeam() async throws {
        let (kit, handle) = try await openEstate()
        let palace = try makeKGPalace()
        defer { try? FileManager.default.removeItem(at: palace) }

        let report = try await PalaceBridge(kit: kit).importPalace(
            at: palace, into: handle, now: PalaceImportTestSupport.fixedNow)

        #expect(report.drawersWritten == 1, "the entity must be the one drawer written")
        let after = try await estateCounts(kit, handle)
        #expect(after == EstateCounts(drawers: 1, tunnels: 0, facts: 1, receipts: 1))
    }

    // MARK: - MemPalaceChromaAdapter common open (reached through VaultBridge.importMemPalace)

    @Test("a refused adapter open reaches importMemPalace as the typed init refusal, with unchanged estate counts")
    func adapterOpenRefusalReachesImportMemPalace() async throws {
        let (kit, handle) = try await openEstate()
        let palace = try makeChromaPalace()
        defer { try? FileManager.default.removeItem(at: palace) }
        let bridge = VaultBridge(kit: kit)
        let before = try await estateCounts(kit, handle)

        let seam = EstateEncryptionMigrator.SQLiteInitializeOverride { refusalRC }
        let thrown = await EstateEncryptionMigrator.$sqliteInitializeOverride.withValue(seam) {
            await errorThrown {
                try await bridge.importMemPalace(at: palace, into: handle, now: PalaceImportTestSupport.fixedNow)
            }
        }

        try expectInitRefusal(thrown, seam: seam)
        let after = try await estateCounts(kit, handle)
        #expect(after == before, "a refused adapter import changed the observed estate counts: \(before) -> \(after)")
    }

    @Test("the same chroma palace imports both rows through importMemPalace with no seam installed")
    func adapterPalaceImportsWithoutTheSeam() async throws {
        let (kit, handle) = try await openEstate()
        let palace = try makeChromaPalace()
        defer { try? FileManager.default.removeItem(at: palace) }

        let report = try await VaultBridge(kit: kit).importMemPalace(
            at: palace, into: handle, now: PalaceImportTestSupport.fixedNow)

        #expect(report.drawersWritten == Self.chromaRows.count)
        let after = try await estateCounts(kit, handle)
        #expect(after.drawers == Self.chromaRows.count)
        #expect(after.receipts == 1, "a successful import must write one observable VaultKit receipt")
    }
}
