import Dispatch
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import QueueKit
import Testing
@testable import GeniusLocusKit
import NeuronKit

@Suite("Estate THETA retrain duty claim")
struct EstateThetaRetrainHookClaimTests {
    @Test(arguments: [
        ("leaseHeld", false, true),
        ("normal", true, false),
        ("degraded", false, true),
        ("providerOnly", true, false),
    ])
    func retrain(testCase: (String, Bool, Bool)) async throws {
        let (caseName, expectedCompleted, expectedOwed) = testCase
        let root = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: root) }
        let url = root.appendingPathComponent("estate.sqlite")
        let token = try #require(try EstateDatabaseClassifier.sqliteFile(at: url))
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url), encryptionConfig: .plaintext))
        let owner = OwnerCredentials(ownerIdentifier: "theta-retrain-claim")
        let now = Date()
        let initial = GeniusLocusKit()
        let initialHandle = try await initial.provision(
            newDatabase: token, storage: storage, owner: owner,
            params: EstateProvisionParams(estateName: "THETA claim", kind: .glk,
                zoomWindowLow: 1, zoomWindowHigh: 10, frameworkProfile: "KnowledgeWork",
                syncMode: .none, lifetime: .ephemeral), embeddingModels: [.deterministic], now: now)
        let kit: GeniusLocusKit
        let handle: EstateHandle
        if caseName == "providerOnly" {
            kit = initial
            handle = initialHandle
        } else {
            try await initial.close(initialHandle)
            let reopened = try SQLiteStorage(configuration: EstateConfiguration(
                estateID: UUID(), backend: .sqlite(url: url), encryptionConfig: .plaintext))
            kit = GeniusLocusKit()
            handle = try await kit.open(storage: reopened, owner: owner,
                identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
            try await kit.wireGLKSubstores(for: handle, backingStorage: reopened, now: now)
        }
        let corpus = try #require(await kit.corpusKits[handle])
        if caseName != "providerOnly" {
            let frames = (0..<25).map { i in
                CaptureFrame(content: "orchard passage \(i) harbor tide lantern", channel: .typed,
                    room: "growth", latticeAnchor: .udc("000"), addedBy: "theta-claim",
                    embeddingModelID: "deterministic", sensitivity: .normal, wing: "bench")
            }
            let drawers = try await kit.captureBatch(handle, frames, now: now)
            for drawer in drawers {
                try #require(try await corpus.indexContentStructural(id: drawer.id, now: now))
            }
        }
        try #require(try await kit.basisRetrainOwed(for: handle) == (caseName != "providerOnly"))
        try #require(try await corpus.providerTrainOwed())

        if caseName == "degraded" {
            await kit.setRetrainingBudgetOverride(.some(.init(
                maxDocuments: 1, maxSweeps: 1, deadline: ContinuousClock.now.advanced(by: .seconds(-1)))))
        }
        let lease = DrainLease(directory: root, stream: "duty-claim-retrain-basis", instanceToken: "foreign-holder")
        let heartbeatQueue = DispatchQueue(label: "theta-retrain-claim-heartbeat")
        let timer = DispatchSource.makeTimerSource(queue: heartbeatQueue)
        if caseName == "leaseHeld" {
            try #require(lease.tryAcquire(now: Date()))
            timer.schedule(deadline: .now(), repeating: .seconds(1))
            timer.setEventHandler { lease.heartbeat(now: Date()) }
        }
        timer.resume()
        defer {
            timer.cancel()
            heartbeatQueue.sync {}
            if caseName == "leaseHeld" { lease.release() }
        }

        let hook = EstateThetaBasisRetrainHook(handle: handle, kit: kit)
        let completed = try await hook.retrain(now: now)
        #expect(completed == expectedCompleted)
        #expect(try await kit.basisRetrainOwed(for: handle) == expectedOwed)
        if caseName != "leaseHeld" {
            #expect(try await corpus.providerTrainOwed() == false)
        }
        try await kit.close(handle)
    }
}
