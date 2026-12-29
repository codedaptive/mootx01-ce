import Testing
import Foundation
import GeniusLocusKit
import QueueKit
import VaultKit

@Suite("Vault import retrain request")
struct ImportRetrainRequestTests: ImportTailFactPassEstate {
    enum ImportKind: Sendable, Equatable { case vault, json, palace }

    static let freshImports: [(ImportKind, ServeTransport, Int?, Int)] = [
        (.vault, .resident, nil, 1),
        (.vault, .stdio, nil, 0),
        (.json, .resident, 1, 1),
        (.json, .stdio, 1, 0),
        (.palace, .resident, 7, 1),
        (.palace, .stdio, 7, 0)
    ]

    @Test("fresh import queues retrain only for resident transport", arguments: freshImports)
    func freshImportRequestsRetrainForResident(
        kind: ImportKind, transport: ServeTransport, expectedEnqueue: Int?, expectedJobs: Int
    ) async throws {
        let setup = if kind == .json {
            (directory: "json-retrain", token: "json-retrain-observer",
             estateName: "VaultKit JSON Retrain Estate", owner: "vaultkit-json-retrain-tests")
        } else {
            (directory: "import-retrain", token: "vaultkit-retrain-observer",
             estateName: "VaultKit Import Retrain Estate", owner: "vaultkit-import-retrain-tests")
        }
        let dir = try retrainDirectory(setup.directory)
        defer { try? FileManager.default.removeItem(at: dir) }
        let lease = try acquireImportLease(in: dir, token: setup.token)
        defer { lease.release() }
        let encodeLease = kind == .json
            ? try acquireImportLease(in: dir, stream: "encode", token: "json-encode-observer") : nil
        defer { encodeLease?.release() }

        let (kit, handle, configuration) = try await provisionReimportEstate(
            at: dir, estateName: setup.estateName, owner: setup.owner)
        await kit.setServeTransport(handle, transport)
        let now = Date(timeIntervalSince1970: 1_800_000_000)
        let enqueued = switch kind {
        case .vault:
            try await VaultBridge(kit: kit).importVault(
                at: writeRetrainVault(in: dir), into: handle, now: now).enqueuedForEncode
        case .json:
            try await JsonImportBridge(kit: kit).importSeed(
                at: writeRetrainSeed(in: dir), into: handle, now: now).enqueuedForEncode
        case .palace:
            try await PalaceBridge(kit: kit).importPalace(
                at: PalaceImportTestSupport.fixturePalaceURL, into: handle, now: now).enqueuedForEncode
        }
        if let expectedEnqueue {
            #expect(enqueued == expectedEnqueue)
        }
        #expect(try await retrainJobCount(configuration: configuration) == expectedJobs)
        if let encodeLease {
            try #require(await kit.derivedRebuildActive(for: handle))
            encodeLease.release()
        }
        try await kit.close(handle)
    }

    @Test("unchanged JSON reimport does not request retrain")
    func unchangedJsonReimportDoesNotQueueRetrain() async throws {
        let dir = try retrainDirectory("json-reimport")
        defer { try? FileManager.default.removeItem(at: dir) }
        let lease = try acquireImportLease(in: dir, token: "json-reimport")
        defer { lease.release() }
        let (kit, handle, configuration) = try await provisionReimportEstate(
            at: dir, estateName: "VaultKit Reimport Estate", owner: "vaultkit-reimport-tests")
        let seed = try writeRetrainSeed(in: dir)
        let bridge = JsonImportBridge(kit: kit)
        let now = Date(timeIntervalSince1970: 1_800_000_000)
        let first = try await bridge.importSeed(at: seed, into: handle, now: now)
        #expect(first.enqueuedForEncode == 1)
        try await waitForDerivedRebuild(kit, handle)
        try await kit.awaitEncodeDrain(for: handle, timeout: .seconds(60))
        await kit.setServeTransport(handle, .resident)
        let report = try await bridge.importSeed(at: seed, into: handle, now: now)
        #expect(report.enqueuedForEncode == 0)
        #expect(try await retrainJobCount(configuration: configuration) == 0)
        try await kit.close(handle)
    }

    @Test("unchanged vault reimport does not request retrain")
    func unchangedVaultReimportDoesNotQueueRetrain() async throws {
        let dir = try retrainDirectory("vault-reimport")
        defer { try? FileManager.default.removeItem(at: dir) }
        let lease = try acquireImportLease(in: dir, token: "vault-reimport")
        defer { lease.release() }
        let (kit, handle, configuration) = try await provisionReimportEstate(
            at: dir, estateName: "VaultKit Reimport Estate", owner: "vaultkit-reimport-tests")
        let vault = try writeRetrainVault(in: dir)
        let bridge = VaultBridge(kit: kit)
        let now = Date(timeIntervalSince1970: 1_800_000_000)
        _ = try await bridge.importVault(at: vault, into: handle, now: now)
        try await kit.awaitEncodeDrain(for: handle, timeout: .seconds(60))
        await kit.setServeTransport(handle, .resident)
        let report = try await bridge.importVault(at: vault, into: handle, now: now)
        #expect(report.enqueuedForEncode == 0)
        #expect(try await retrainJobCount(configuration: configuration) == 0)
        try await kit.close(handle)
    }

    @Test("unchanged palace reimport does not request retrain")
    func unchangedPalaceReimportDoesNotQueueRetrain() async throws {
        let dir = try retrainDirectory("palace-reimport")
        defer { try? FileManager.default.removeItem(at: dir) }
        let lease = try acquireImportLease(in: dir, token: "palace-reimport")
        defer { lease.release() }
        let (kit, handle, configuration) = try await provisionReimportEstate(
            at: dir, estateName: "VaultKit Reimport Estate", owner: "vaultkit-reimport-tests")
        let bridge = PalaceBridge(kit: kit)
        let now = Date(timeIntervalSince1970: 1_800_000_000)
        _ = try await bridge.importPalace(at: PalaceImportTestSupport.fixturePalaceURL, into: handle, now: now)
        try await waitForDerivedRebuild(kit, handle)
        try await kit.awaitEncodeDrain(for: handle, timeout: .seconds(60))
        await kit.setServeTransport(handle, .resident)
        let report = try await bridge.importPalace(
            at: PalaceImportTestSupport.fixturePalaceURL, into: handle, now: now)
        #expect(report.enqueuedForEncode == 0)
        #expect(try await retrainJobCount(configuration: configuration) == 0)
        try await kit.close(handle)
    }
}
