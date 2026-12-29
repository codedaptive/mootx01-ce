import Foundation
import Testing
import LocusKit
import GeniusLocusKit
@testable import VaultKit

@Suite("VaultBridge concurrent import")
struct VaultBridgeConcurrentImportTests: JsonImportSuite {
    @Test(
        "each import queues behind a held estate and writes nothing until it is released",
        .timeLimit(.minutes(1)),
        arguments: ["vault", "filteredVault", "reconciling", "memPalace", "palace", "seed"]
    )
    func importHoldsExclusionFromSnapshotThroughCaptureWindow(_ entry: String) async throws {
        let fixtures = VaultBridgeTests()
        let (kit, handle) = try await fixtures.openEstate()
        let vault = try fixtures.seedVault()
        defer { try? FileManager.default.removeItem(at: vault) }
        let palace = fixtures.makeTempVault()
        defer { try? FileManager.default.removeItem(at: palace) }
        if entry == "memPalace" || entry == "palace" {
            let directory = palace.appendingPathComponent("palace", isDirectory: true)
            try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
            let source = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
                .appendingPathComponent("Fixtures/mempalace/palace/chroma.sqlite3")
            try FileManager.default.copyItem(at: source, to: directory.appendingPathComponent("chroma.sqlite3"))
        }
        let now = Date(timeIntervalSince1970: 1_790_000_000)
        let exclusion = EstateImportExclusion.shared
        let estate = handle.estateUUID
        try await exclusion.acquire(estate)
        var holding = true
        defer { if holding { exclusion.release(estate) } }

        let importing = Task { () throws -> Int in
            let bridge = VaultBridge(kit: kit, mapping: DrawerMapping())
            switch entry {
            case "vault":
                return try await bridge.importVault(at: vault, into: handle, now: now).drawersWritten
            case "filteredVault":
                return try await bridge.importVault(
                    at: vault, includingPaths: ["Chem/Aromatics.md"], into: handle, now: now).drawersWritten
            case "reconciling":
                return try await bridge.importVaultReconciling(
                    at: vault, allPaths: ["Chem/Aromatics.md"], candidatePaths: [],
                    into: handle, now: now).report.drawersWritten
            case "memPalace":
                return try await bridge.importMemPalace(at: palace, into: handle, now: now).drawersWritten
            case "palace":
                return try await PalaceBridge(kit: kit).importPalace(at: palace, into: handle, now: now).drawersWritten
            default:
                let report = try await JsonImportBridge(kit: kit).importSeed(
                    at: Self.fixtureSeedURL, into: handle, now: now)
                #expect(report.factsWritten == 2)
                #expect(report.tunnelsCreated == 2)
                return report.drawersWritten
            }
        }
        for _ in 0..<100_000 {
            if exclusion.waiterCount(estate) == 1 { break }
            await Task.yield()
        }
        #expect(exclusion.waiterCount(estate) == 1)
        let before = try await fixtures.currentDrawers(kit, handle, now: now)
        #expect(before.isEmpty)
        exclusion.release(estate)
        holding = false
        let written = try await importing.value
        switch entry {
        case "memPalace", "palace": #expect(written == 5)
        case "seed": #expect(written == 3)
        default: #expect(written == 1)
        }
        #expect(exclusion.waiterCount(estate) == nil)
    }

    @Test("concurrent imports preserve one copy of each note and reference", arguments: [0, 1, 2])
    func concurrentImportsAreIdempotent(_ repetition: Int) async throws {
        let fixtures = VaultBridgeTests()
        let (kit, handle) = try await fixtures.openEstate()
        let vault = try fixtures.seedVault()
        defer { try? FileManager.default.removeItem(at: vault) }
        try fixtures.write("Benzene is an aromatic compound.", to: vault.appendingPathComponent("Chem/Benzene.md"))

        let now = Date(timeIntervalSince1970: 1_790_000_000)
        let reports = try await withThrowingTaskGroup(of: ImportReport.self) { group in
            for _ in 0..<6 {
                group.addTask {
                    let bridge = VaultBridge(kit: kit, mapping: DrawerMapping())
                    return try await bridge.importVault(at: vault, into: handle, now: now)
                }
            }
            var reports: [ImportReport] = []
            for try await report in group { reports.append(report) }
            return reports
        }

        #expect(reports.filter { $0.drawersWritten == 2 && $0.drawersUpdated == 0 }.count == 1)
        #expect(reports.filter {
            $0.drawersWritten == 0 && $0.drawersUpdated == 0 && $0.drawersSkippedUnchanged == 2
        }.count == 5)

        let active = try await fixtures.currentDrawers(kit, handle, now: now)
        #expect(active.count == 2)
        let a = try #require(active.first { $0.content.contains("A study of") })
        let b = try #require(active.first { $0.content.contains("Benzene is an aromatic compound.") })
        for drawer in [a, b] {
            let versions = try await kit.drawers(in: handle, carryingLineages: [drawer.lineageID])
            #expect(versions.count == 1)
            #expect(versions.filter { $0.id == drawer.id }.count == 1)
        }

        let names = try await fixtures.resolveNames(a, kit: kit, handle: handle)
        let tunnels = try await kit.recallTunnels(handle, wing: names.wing)
        let references = tunnels.filter { $0.kind == .references && $0.originClass == .imported }
        #expect(references.count == 1)
        #expect(references.filter { $0.sourceDrawerId == a.id && $0.label == "Benzene" }.count == 1)
    }
}
