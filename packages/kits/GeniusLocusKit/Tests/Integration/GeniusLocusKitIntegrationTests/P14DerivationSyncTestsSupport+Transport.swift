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

// P14DerivationSyncTests support: opening an estate, the sync manifest, and the explicit send, read and
// clock helpers the tests drive transport with.

extension P14DerivationSyncTests {
    func open(_ storage: InMemoryStorage, estateID: String) async throws -> (GeniusLocusKit, EstateHandle) {
        let owner = OwnerCredentials(ownerIdentifier: "p14-owner")
        let newDatabase = try await newEstateDatabase(storage)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        let drawers = try await DrawerStore(storage: storage, now: now)
        try await drawers.setMeta(key: "estate_uuid", value: estateID)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: owner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        _ = try await GLKMigrationCatalog.createCurrentLayout(kit: kit, handle: handle, newDatabase: newDatabase, now: now)
        try await kit.permitFactExtractionForTesting(for: handle, now: now)
        return (kit, handle)
    }

    func manifest(hook: (@Sendable (AppliedBatch) async throws -> Void)? = nil) -> SyncManifest {
        DerivationTransferTables.manifest(zoneIdentifier: "p14-product-artifacts", hook: hook)
    }

    func rows(_ storage: any Storage, _ table: String) async throws -> [StorageRow] {
        try await storage.rowStore.query(table: table, where: nil, orderBy: [], limit: nil, offset: nil)
    }

    func acceptancePolicy(_ result: DerivationResult, ranks: [String: Int]? = nil) -> DerivationAcceptancePolicy {
        .init(taskID: result.workKey.taskID, semanticRecipeID: result.workKey.semanticRecipeID,
            catalogID: result.workKey.catalogID, targetPolicyRevision: result.workKey.targetPolicyRevision,
            qualityRanks: ranks ?? [result.qualityProfileID: 1])
    }

    /// Detaches one fixture engine's background drain. See
    /// `removeDrainDebouncerForExplicitTransport()`.
    func detachBackgroundDrain(_ engine: CloudKitSyncEngine) async {
        await engine.stateActor.removeDrainDebouncerForExplicitTransport()
    }

    func send(_ p: Pair, table: String, values: [StorageRow]? = nil) async throws {
        for row in values ?? p.rows[table] ?? [] {
            // Re-writing a producer row the duty wrote before sync was enabled
            // changes no column. `derivation_results` declares an excluded
            // column (`quality_rank`), so the engine drops such an update as a
            // storm kill; the row is removed without an outbound record and
            // written back as an insert, which ships with the rank stripped.
            if table == "derivation_results", case let .text(id)? = row["id"] {
                _ = try await p.sa.rowStore.deleteSync(table: table,
                    where: .eq(Column(table: table, name: "id"), .text(id)))
            }
            guard let key = Self.outboxKey(table: table, row: row) else {
                Issue.record("send: a \(table) row has no text primary key")
                continue
            }
            let before = Set(try await OutboxStore.readBatch(from: p.sa, limit: Int.max).map(\.id))
            // The write TwoEstateFixture.writeLocal makes, without its outbox wait:
            // awaitOwnEntries is that wait, and it prints the row while it is missing.
            _ = try await p.sa.rowStore.upsert(table: table, values: row.values,
                conflictColumns: [Self.primaryKeyColumn(table)])
            try await awaitOwnEntries(p, keys: [key], notIn: before)
            try await pushOwnEntries(p, label: "send \(table) \(key.rowKey.prefix(8))")
        }
        _ = try await p.transport.engineB.pull()
    }

    func sendAll(_ p: Pair) async throws {
        for table in ["nodes", "drawers"] + Self.artifactTables { try await send(p, table: table) }
    }

    func visible(_ p: Pair) async throws -> [KGFact] {
        let estate = try await p.b.estate(for: p.bh)
        return try await estate.allKGFacts().filter { $0.sourceDrawerID == p.source.id }
    }

    func canonicalPayload(_ storage: any Storage, resultID: String) async throws -> Data {
        let parts = try await rows(storage, "derivation_result_parts").filter {
            $0["result_id"] == .text(resultID) && $0["artifact_id"] == .text("canonical-facts-v1")
        }.sorted { lhs, rhs in
            guard case let .int(a)? = lhs["part_index"], case let .int(b)? = rhs["part_index"] else { return false }
            return a < b
        }
        try #require(!parts.isEmpty)
        var payload = Data()
        for part in parts {
            guard case let .blob(bytes)? = part["payload"] else { throw P14FailedHook.Failure.interrupted }
            payload.append(bytes)
        }
        return payload
    }

    /// Rewrites the receiver's copy of the source drawer under the lowercase
    /// spelling of its id, as a Rust peer stores it, while the result keeps
    /// naming it in Swift's uppercase spelling (LOCUSKIT_SPEC § ID binding).
    func storeSourceLowercase(_ p: Pair) async throws {
        try #require(p.source.id != p.source.id.lowercased(), "the source id is a UUID in uppercase")
        var values = try #require(try await rows(p.sb, "drawers").first { $0["id"] == .text(p.source.id) }).values
        values["id"] = .text(p.source.id.lowercased())
        _ = try await p.sb.rowStore.deleteSync(table: "drawers", where: .eq(Column(table: "drawers", name: "id"), .text(p.source.id)))
        _ = try await p.sb.rowStore.insertSync(table: "drawers", values: values)
    }

    func storedRank(_ storage: any Storage, _ resultID: String) async throws -> Int64? {
        let row = try await storage.rowStore.query(table: "derivation_results",
            where: .eq(Column(table: "derivation_results", name: "id"), .text(resultID)), orderBy: [], limit: 1, offset: nil).first
        if case let .int(rank)? = row?["quality_rank"] { return rank }
        return nil
    }

    /// Establishes producer-after-receiver ordering without waiting for wall-clock time.
    func advanceProducerClock(_ p: Pair) async throws {
        let peer = await p.transport.engineB.stateActor.hlcGenerator.currentTime()
        try await p.transport.engineA.stateActor.advanceClock(after: peer, now: EpochMillis.from(now))
    }
}
