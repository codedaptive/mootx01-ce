// The six real-estate paths share setup and cover the same provenance vectors.
import Foundation
import Testing
import GeniusLocusKitTestSupport
import PersistenceKit
import PersistenceKitInMemory
import SubstrateKernel
import SubstrateTypes
@testable import LocusKit
@testable import GeniusLocusKit

private extension GeniusLocusKit {
    func fingerprintAllDrawers(handle: EstateHandle, now: Date) async throws {
        let estate = try estate(for: handle)
        for drawer in try await estate.allDrawers() where !drawer.content.isEmpty {
            try await writeStructuralFingerprint(handle: handle, drawerID: drawer.id, content: drawer.content, now: now)
        }
    }
}

@Suite("Fail-closed provenance persistence")
struct ProvenanceFailClosedPersistenceTests {
    static let cases: [(Int64, Int64)] = [(8, 48), (63, 48), (16, 16)]
    static let capturedAt = Date(timeIntervalSince1970: 1_709_618_828)
    static let bodies = [
        "Project Falcon deadline moved to March. Falcon deploy target is the staging cluster. Maria owns the Falcon rollout checklist.",
        "Project Falcon deadline moved to March. Falcon deploy target is the staging cluster. Maria owns the Falcon rollout checklist now.",
        "Project Falcon deadline moved to March again. Falcon deploy target is the staging cluster. Maria owns the Falcon rollout checklist.",
        "Project Falcon deadline moved to March. Falcon deploy target remains the staging cluster. Maria owns the Falcon rollout checklist."
    ]
    static let fifth = "Project Falcon deadline moved to March. Falcon deploy target is the staging cluster. Maria confirmed the Falcon rollout checklist."

    private func openEstate() async throws -> (GeniusLocusKit, EstateHandle, InMemoryStorage) {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let params = EstateProvisionParams(estateName: "Provenance test", kind: .glk,
            zoomWindowLow: 1, zoomWindowHigh: 10, frameworkProfile: "KnowledgeWork", syncMode: .none, lifetime: .ephemeral)
        let handle = try await kit.provision(newDatabase: try await newEstateDatabase(storage), storage: storage,
            owner: OwnerCredentials(ownerIdentifier: "provenance-test"), params: params, embeddingModels: [.deterministic], now: Self.capturedAt)
        return (kit, handle, storage)
    }

    private func frame(_ content: String) -> CaptureFrame {
        CaptureFrame(content: content, channel: .typed, room: "inbox", latticeAnchor: .udc("000"),
                     addedBy: "provenance-test", embeddingModelID: "test-model-v1")
    }

    private func setRaw(_ raw: Int64, drawer: Drawer, storage: any Storage) async throws {
        let provenance = BitField.writeField(raw, into: drawer.provenance, shift: 30, width: 6)
        _ = try await storage.rowStore.update(table: "drawers", values: ["provenance": .bitmap(provenance)],
            where: .eq(Column(table: "drawers", name: "id"), .text(drawer.id)))
    }

    private func prepareCluster(_ kit: GeniusLocusKit, _ handle: EstateHandle) async throws -> [Drawer] {
        var rows: [Drawer] = []
        for body in Self.bodies {
            rows.append(try await kit.capture(handle, frame(body), now: Self.capturedAt))
        }
        return rows
    }

    private func sweep(_ kit: GeniusLocusKit, _ handle: EstateHandle, now: Date) async throws {
        _ = try await kit.fingerprintAllDrawers(handle: handle, now: now)
        let count = try await kit.consolidationSweep(handle: handle,
            distillFn: GeniusLocusKit.defaultDistillFn, now: now.addingTimeInterval(91 * 86_400))
        #expect(count == 1)
    }

    @Test(arguments: cases)
    func consolidationPersistsUndeclaredProvenanceAsSecret(_ raw: Int64, _ expected: Int64) async throws {
        let (kit, handle, storage) = try await openEstate()
        let rows = try await prepareCluster(kit, handle)
        try await setRaw(raw, drawer: rows[0], storage: storage)
        try await sweep(kit, handle, now: Date())
        let estate = try await kit.estate(for: handle)
        let vague = try #require(try await estate.allDrawers().first { $0.isVague })
        #expect(BitField.extractField(vague.provenance, shift: 30, width: 6) == expected)
    }

    @Test(arguments: cases)
    func foldInPersistsUndeclaredProvenanceAsSecret(_ raw: Int64, _ expected: Int64) async throws {
        let (kit, handle, storage) = try await openEstate()
        _ = try await prepareCluster(kit, handle)
        let now = Date()
        try await sweep(kit, handle, now: now)
        let aged = now.addingTimeInterval(91 * 86_400)
        let fifth = try await kit.capture(handle, frame(Self.fifth), now: Self.capturedAt)
        try await setRaw(raw, drawer: fifth, storage: storage)
        _ = try await kit.fingerprintAllDrawers(handle: handle, now: aged.addingTimeInterval(3_600))
        var config = ConsolidationConfig()
        config.hammingCeiling = 90
        let report = try await kit.consolidationSweepReport(handle: handle,
            distillFn: GeniusLocusKit.defaultDistillFn, now: aged.addingTimeInterval(92 * 86_400), config: config)
        #expect(report.foldIns == 1)
        let estate = try await kit.estate(for: handle)
        let v2 = try #require(try await estate.allDrawers().first { $0.isVague && $0.state != .superseded })
        #expect(BitField.extractField(v2.provenance, shift: 30, width: 6) == expected)
    }

    @Test(arguments: cases)
    func repairProloguePromotesUndeclaredConstituentProvenance(_ raw: Int64, _ expected: Int64) async throws {
        let (kit, handle, storage) = try await openEstate()
        let rows = try await prepareCluster(kit, handle)
        let now = Date()
        try await sweep(kit, handle, now: now)
        let estate = try await kit.estate(for: handle)
        let vague = try #require(try await estate.allDrawers().first { $0.isVague })
        #expect(BitField.extractField(vague.provenance, shift: 30, width: 6) == 0)
        try await setRaw(raw, drawer: rows[0], storage: storage)
        let report = try await kit.consolidationSweepReport(handle: handle,
            distillFn: GeniusLocusKit.defaultDistillFn, now: now.addingTimeInterval(92 * 86_400))
        #expect(report.repairedItems == 1)
        let repaired = try #require(try await estate.allDrawers().first { $0.id == vague.id })
        #expect(BitField.extractField(repaired.provenance, shift: 30, width: 6) == expected)
    }

    @Test(arguments: cases)
    func branchCopiesPersistUndeclaredProvenanceAsSecret(_ raw: Int64, _ expected: Int64) async throws {
        let (kit, handle, storage) = try await openEstate()
        let source = try await kit.capture(handle, frame("derive source"), now: Self.capturedAt)
        try await setRaw(raw, drawer: source, storage: storage)
        let branch = try await kit.glkDeriveBranch(name: "derive", from: handle, now: Self.capturedAt)
        let rows = try await branch.recall(RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .full, ordering: .byEventTimeDesc), now: Self.capturedAt)
        let copy = try #require(rows.first { $0.content == "derive source" })
        #expect(BitField.extractField(copy.provenance, shift: 30, width: 6) == expected)
    }

    @Test(arguments: cases)
    func promoteBranchPersistsUndeclaredProvenanceAsSecret(_ raw: Int64, _ expected: Int64) async throws {
        let (kit, handle, _) = try await openEstate()
        let branch = try await kit.glkDeriveBranch(name: "promote", from: handle, now: Self.capturedAt)
        let source = try await branch.capture(frame("promote source"), now: Self.capturedAt.addingTimeInterval(1))
        let concrete = try #require(branch as? EstateBranch)
        let storage = await concrete.branchEstate.nodeStore.storage
        try await setRaw(raw, drawer: source, storage: storage)
        try await kit.glkPromoteBranch(branch, replacing: handle, now: Self.capturedAt.addingTimeInterval(2))
        let estate = try await kit.estate(for: handle)
        let copy = try #require(try await estate.allDrawers().first { $0.content == "promote source" })
        #expect(BitField.extractField(copy.provenance, shift: 30, width: 6) == expected)
    }

    @Test(arguments: cases)
    func mergeDrawersPersistsUndeclaredProvenanceAsSecret(_ raw: Int64, _ expected: Int64) async throws {
        let (kit, handle, _) = try await openEstate()
        let branch = try await kit.glkDeriveBranch(name: "merge", from: handle, now: Self.capturedAt)
        let source = try await branch.capture(frame("merge source"), now: Self.capturedAt.addingTimeInterval(1))
        let concrete = try #require(branch as? EstateBranch)
        let storage = await concrete.branchEstate.nodeStore.storage
        try await setRaw(raw, drawer: source, storage: storage)
        _ = try await kit.glkMergeDrawers([source.id], from: branch, into: handle, now: Self.capturedAt.addingTimeInterval(2))
        let estate = try await kit.estate(for: handle)
        let copy = try #require(try await estate.allDrawers().first { $0.content == "merge source" })
        #expect(BitField.extractField(copy.provenance, shift: 30, width: 6) == expected)
    }
}
