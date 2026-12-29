import CloudKit
import ConvergenceKit
import ConvergenceKitCloudKit
import FactExtractionKit
import Foundation
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import LatticeLib
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import ConvergenceKitCloudKit
@testable import ConvergenceKitCloudKitTestSupport
@_spi(Testing) @testable import GeniusLocusKit

// P14DerivationSyncTests: the product receiver session and hook, configured trust, and recovery after a
// failed post-apply hook.

extension P14DerivationSyncTests {
    @Test("product receiver session installs the post-apply hook and recovers without another pull")
    func productSessionHookAndRecovery() async throws {
        let p = try await pair()
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let trusted = QualifiedWorkerProfile(taskID: p.result.workKey.taskID, language: "en",
            shapeIDs: Set(p.result.coverage.requestedShapeIDs), packageID: p.result.packageID,
            providerRecipeID: p.result.providerRecipeID, contractVersion: 1,
            qualityProfileID: p.result.qualityProfileID, rank: 1)
        let worker = PreferredWorkerConfiguration(localDeviceID: "receiver", language: "en",
            authorizedScopeRef: "p14-fixture", catalog: [trusted], resourceClass: .mobile)
        try JSONEncoder().encode(worker).write(to: directory.appendingPathComponent("qualified-workers.json"))
        // This is the same file loader the actual bridge/daemon startup calls.
        let configuration = try DerivationReceiverConfiguration.load(directory: directory)
        let loaded = try #require(configuration)
        let session = DerivationSyncSession(kit: p.b, handle: p.bh, policies: loaded.policies)
        let configured = session.installing(on: manifest())
        let hook = try #require(configured.postApplyIntegrityHook)
        try await sendAll(p)
        #expect(try await visible(p).isEmpty)
        // The production closure takes exactly the transport AppliedBatch contract.
        try await hook(AppliedBatch(storage: p.sb, appliedByTable: [:], deletedByTable: [:]))
        #expect(try await visible(p).count == 1)
        _ = try await session.recover(now: now)
        let left = try await p.transport.outboxCountB()
        #expect(left == 0, "the configured receiver's acceptance and recovery ship nothing; they left \(left) outbox entries")
        #expect(await p.extractor.calls == 1)
    }

    @Test("local profile configuration rejects package substitution and requires explicit baseline permission")
    func configuredTrustMatchesPackageAndBaseline() async throws {
        let p = try await pair()
        let profile = QualifiedWorkerProfile(taskID: p.result.workKey.taskID, language: "en",
            shapeIDs: Set(p.result.coverage.requestedShapeIDs), packageID: p.result.packageID,
            providerRecipeID: p.result.providerRecipeID, contractVersion: 1,
            qualityProfileID: p.result.qualityProfileID, rank: 0)
        let worker = PreferredWorkerConfiguration(localDeviceID: "receiver", language: "en",
            authorizedScopeRef: "p14-fixture", catalog: [profile], resourceClass: .mobile)
        let encoded = try JSONEncoder().encode(worker)
        #expect(try DerivationReceiverConfiguration.decode(encoded).policies.policy(for: p.result) == nil)
        var document = try #require(JSONSerialization.jsonObject(with: encoded) as? [String: Any])
        document["allowBaselineReceiverProfiles"] = true
        let configured = try DerivationReceiverConfiguration.decode(JSONSerialization.data(withJSONObject: document))
        #expect(configured.policies.policy(for: p.result)?.qualityRanks[p.result.qualityProfileID] == 0)
        let substitution = try DerivationResult(workKey: p.result.workKey, producerDeviceID: "remote",
            packageID: "unapproved-package", providerRecipeID: p.result.providerRecipeID,
            qualityProfileID: p.result.qualityProfileID, outcome: p.result.outcome,
            coverage: p.result.coverage, artifactRefs: p.result.artifactRefs, createdAt: 1)
        try await DerivationStore(storage: p.sb).stage(substitution)
        #expect(try await p.b.acceptTransferredDerivation(p.bh, resultID: substitution.resultID,
            policies: configured.policies, now: now) == .refused)
    }

    @Test("failed post-apply hook preserves transported rows and local recovery needs no new pull")
    func hookFailureRecoveryAndManifestBoundaries() async throws {
        let f = try P14Fixture.load(); let hook = P14FailedHook(); let p = try await pair(failedHook: hook)
        let tableNames = Set(manifest().tables.map(\.name))
        #expect(Set(Self.artifactTables).isSubset(of: tableNames))
        #expect(Set(f.localOnly).isDisjoint(with: tableNames))
        try await sendAll(p)
        #expect(await hook.calls > 0)
        #expect(try await DerivationStore(storage: p.sb).result(id: p.result.resultID) == p.result)
        #expect(try await visible(p).isEmpty)
        // Recovery calls no pull at all: a quiet transport must not strand accepted work.
        let first = try await p.b.reconcileDerivedArtifacts(p.bh, limit: 64, now: now, policies: p.policies)
        #expect(first.accepted == 1 && first.invalid == 0)
        #expect(try await visible(p).count == 1)
        _ = try await p.b.reconcileDerivedArtifacts(p.bh, limit: 64, now: now.addingTimeInterval(1), policies: p.policies)
        let left = try await p.transport.outboxCountB()
        #expect(left == 0, "local recovery after the failed hook ships nothing; it left \(left) outbox entries")
        #expect(try await p.transport.engineB.push().pushed == 0)
        #expect(await p.extractor.calls == 1)
    }
}
