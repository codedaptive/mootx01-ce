import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import SubstrateTypes
import Testing
@testable import GeniusLocusKit
import NeuronKit

@Suite("Estate THETA retrain enqueue refusal")
struct EstateThetaRetrainHookRefusalTests {
    // No Rust twin: a Rust governor tick on a closed handle stops at the THETA
    // reader (autonomic_governor_impl.rs, `EstateDreamingReader::new` Err arm)
    // before the retrain duty, and the duty itself is crate-private.
    @Test
    func thetaRetrainStaleHandle() async throws {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: root) }
        let (kit, handle, now) = try await makeRetrainOwedEstate(root: root)
        try await kit.close(handle)
        do {
            _ = try await EstateThetaBasisRetrainHook(handle: handle, kit: kit).retrain(now: now)
            Issue.record("expected estateNotOpen")
        } catch GeniusLocusKitError.estateNotOpen(let estateUUID) {
            #expect(estateUUID == handle.estateUUID)
        } catch {
            Issue.record("expected estateNotOpen, got \(error)")
        }
        let reopened = try await reopenRetrainEstate(root: root, kit: kit, now: now)
        #expect(try await kit.basisRetrainOwed(for: reopened))
        try await kit.close(reopened)
    }

    // Rust twin: theta_retrain_enqueue_refusal_tests.rs.
    @Test
    func thetaRetrainEnqueueRefusal() async throws {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: root) }
        let url = root.appendingPathComponent("estate.sqlite")
        let token = try #require(try EstateDatabaseClassifier.sqliteFile(at: url))
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url), encryptionConfig: .plaintext))
        let owner = OwnerCredentials(ownerIdentifier: "theta-retrain-refusal")
        let now = Date()
        let initial = GeniusLocusKit()
        let initialHandle = try await initial.provision(
            newDatabase: token, storage: storage, owner: owner,
            params: EstateProvisionParams(estateName: "THETA refusal", kind: .glk,
                zoomWindowLow: 1, zoomWindowHigh: 10, frameworkProfile: "KnowledgeWork",
                syncMode: .none, lifetime: .ephemeral), embeddingModels: [.deterministic], now: now)
        try await initial.close(initialHandle)

        let reopened = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url), encryptionConfig: .plaintext))
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: reopened, owner: owner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        try await kit.wireGLKSubstores(for: handle, backingStorage: reopened, now: now)
        let frames = (0..<25).map { i in
            CaptureFrame(content: "orchard passage \(i) harbor tide lantern", channel: .typed,
                room: "growth", latticeAnchor: .udc("000"), addedBy: "theta-refusal",
                embeddingModelID: "deterministic", sensitivity: .normal, wing: "bench")
        }
        let drawers = try await kit.captureBatch(handle, frames, now: now)
        let corpus = try #require(await kit.corpusKits[handle])
        for drawer in drawers {
            try #require(try await corpus.indexContentStructural(id: drawer.id, now: now))
        }
        try #require(try await kit.basisRetrainOwed(for: handle))
        try await kit.setDreamingHLCForTesting(
            HLCGenerator(nodeID: 1, lastPhysical: Int64.max, lastLogical: Int32.max), for: handle)

        let hook = EstateThetaBasisRetrainHook(handle: handle, kit: kit)
        do {
            _ = try await hook.retrain(now: now)
            Issue.record("expected counterExhausted")
        } catch GeniusLocusKitError.counterExhausted {
        }
        #expect(try await kit.basisRetrainOwed(for: handle))
        try await kit.close(handle)
    }
}
