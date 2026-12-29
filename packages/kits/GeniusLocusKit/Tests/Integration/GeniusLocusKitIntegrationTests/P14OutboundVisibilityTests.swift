import Foundation
import Testing
import ConvergenceKit
import GeniusLocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes

@Suite("P14 outbound source visibility")
struct P14OutboundVisibilityTests {
    private func storage() async throws -> InMemoryStorage {
        let s = InMemoryStorage(configuration: .init(estateID: UUID(), backend: .inMemory))
        try await s.open(schema: .init(kitID: "P14VisibilitySources", version: 1, tables: [
            .init(name: "drawers", columns: [.text("id"), .text("content"), .int("adjectiveBitmap")], primaryKey: ["id"]),
            .init(name: "kg_facts", columns: [.text("id"), .text("sourceDrawerID")], primaryKey: ["id"]),
            .init(name: "fact_derivation_bindings", columns: [.text("id"), .text("result_id")], primaryKey: ["id"]),
            .init(name: "kg_fact_canonical_values", columns: [.text("fact_id"), .blob("canonical_payload")], primaryKey: ["fact_id"]),
            .init(name: "derivation_work_claims", columns: [.text("id"), .text("source_id")], primaryKey: ["id"]),
        ]))
        try await s.open(schema: DerivationStore.schemaDeclaration)
        return s
    }
    private func source(_ storage: any Storage, tier: Int64) async throws -> String {
        let id = UUID().uuidString.lowercased()
        _ = try await storage.rowStore.insert(table: "drawers", values: ["id": .text(id),
            "content": .text("Private source body"), "adjectiveBitmap": .int(tier << 6)])
        return id
    }
    private func result(_ source: String) throws -> DerivationResult {
        try .init(workKey: .init(sourceRevision: .init(estateID: "estate", sourceID: source,
            contentDigest: DerivationIdentity.contentDigest("Private source body"), contextRevision: "kind:0"),
            taskID: "fact-extraction", semanticRecipeID: "recipe", catalogID: "catalog", targetPolicyRevision: "1"),
            producerDeviceID: "device", packageID: "package", providerRecipeID: "provider",
            qualityProfileID: "quality", outcome: .completeEmpty,
            coverage: .init(requestedShapeIDs: ["shape"], coveredRangesByShape: [:], complete: true),
            artifactRefs: [], createdAt: 1)
    }
    private func stored(_ s: any Storage, table: String, id: String) async throws -> [String: TypedValue] {
        let row = try await s.rowStore.query(table: table, where: .eq(Column(table: table, name: "id"), .text(id)),
            orderBy: [], limit: 1, offset: nil).first
        return try #require(row).values
    }
    private func record(_ values: [String: TypedValue], table: String, id: String) -> SyncRecord {
        .init(table: table, event: .insert, rowKey: UUID(uuidString: id)!, values: SyncValueMap(values),
              hlc: PackedHLC(HLC(physicalTime: 100, logicalCount: 0, nodeID: 1)), schemaVersion: 1, kitID: "test")
    }

    @Test func allDerivedFamiliesUseCurrentSourceTierIncludingMetadata() async throws {
        let s = try await storage(), gate = DerivationSyncStorage(wrapping: s, sourceAccess: { _, _ in true })
        var manifest = SyncManifest(kitID: "test", schemaVersion: 1, zoneIdentifier: "test", tables: [])
        manifest.outboundAuthorizer = gate
        for tier: Int64 in [0, 16, 32, 48] {
            let sourceID = try await source(s, tier: tier), r = try result(sourceID)
            try await DerivationStore(storage: s).stage(r)
            let fact = UUID().uuidString.lowercased()
            _ = try await s.rowStore.insert(table: "kg_facts", values: ["id": .text(fact), "sourceDrawerID": .text(sourceID)])
            let values = try await stored(s, table: "derivation_results", id: r.resultID)
            let families: [(String, [String: TypedValue])] = [
                ("derivation_results", values),
                ("derivation_result_parts", ["id": .text(UUID().uuidString), "result_id": .text(r.resultID), "payload": .blob(Data("private artifact".utf8))]),
                ("fact_derivation_bindings", ["id": .text(fact), "result_id": .text(r.resultID)]),
                ("kg_fact_canonical_values", ["fact_id": .text(fact), "canonical_payload": .blob(Data("private canonical".utf8))]),
                ("kg_facts", ["id": .text(fact), "sourceDrawerID": .text(sourceID)]),
                ("derivation_work_claims", ["id": .text(UUID().uuidString), "source_id": .text(sourceID)]),
            ]
            for (table, row) in families {
                #expect(try await gate.permitsOutbound(table: table, values: row) == (tier <= 16))
                let outbound = try await manifest.authorizeOutbound(record(row, table: table, id: r.resultID))
                #expect((outbound.values != nil) == (tier <= 16))
                if tier > 16 { #expect(outbound.event == .delete); #expect(outbound.columnHLCs == nil) }
            }
            var forged = values; forged["adjectiveBitmap"] = .int(0)
            #expect(try await gate.permitsOutbound(table: "derivation_results", values: forged) == (tier <= 16))
        }
    }

    @Test func observerRetractsRevokedSourceAndCachedOutboxCannotLeak() async throws {
        let s = try await storage(), gate = DerivationSyncStorage(wrapping: s, sourceAccess: { _, _ in true })
        let restricted = try await source(s, tier: 32), normal = try await source(s, tier: 0)
        var iterator = gate.observer.observe(table: "derivation_results", events: [.insert, .update, .delete]).makeAsyncIterator()
        let secret = try result(restricted), allowed = try result(normal)
        try await DerivationStore(storage: s).stage(secret)
        try await DerivationStore(storage: s).stage(allowed)
        let first = try #require(await iterator.next())
        #expect(first.rowKey == UUID(uuidString: allowed.resultID))
        #expect(first.event == .insert)
        let cached = try await stored(s, table: "derivation_results", id: allowed.resultID)
        _ = try await s.rowStore.update(table: "drawers", values: ["adjectiveBitmap": .int(32 << 6)],
            where: .eq(Column(table: "drawers", name: "id"), .text(normal)))
        // The scan can also retract the source that was already restricted.
        var retracted = false
        for _ in 0..<2 {
            let next = try #require(await iterator.next())
            #expect(next.event == .delete); #expect(next.values == nil)
            if next.rowKey == UUID(uuidString: allowed.resultID) { retracted = true; break }
        }
        #expect(retracted)
        var manifest = SyncManifest(kitID: "test", schemaVersion: 1, zoneIdentifier: "test", tables: [])
        manifest.outboundAuthorizer = gate
        #expect(try await manifest.authorizeOutbound(record(cached, table: "derivation_results", id: allowed.resultID)).values == nil)
        let predicate = StoragePredicate.eq(Column(table: "derivation_results", name: "id"), .text(allowed.resultID))
        #expect(try await gate.rowStore.deleteSync(table: "derivation_results", where: predicate) == 0)
        _ = try await s.rowStore.delete(table: "drawers", where: .eq(Column(table: "drawers", name: "id"), .text(normal)))
        #expect(try await gate.permitsOutbound(table: "derivation_results", values: cached) == false)
        #expect(try await gate.rowStore.deleteSync(table: "derivation_results", where: predicate) == 1)
    }

    @Test func missingSourcesAndLateMetadataFailClosed() async throws {
        let s = try await storage(), gate = DerivationSyncStorage(wrapping: s, sourceAccess: { _, _ in true })
        let unknown = UUID().uuidString.lowercased(), r = try result(unknown)
        try await DerivationStore(storage: s).stage(r)
        let values = try await stored(s, table: "derivation_results", id: r.resultID)
        #expect(try await gate.permitsOutbound(table: "derivation_results", values: values) == false)
        #expect(try await gate.permitsOutbound(table: "derivation_result_parts", values: ["result_id": .text(UUID().uuidString)]) == false)
        #expect(try await gate.permitsOutbound(table: "fact_derivation_bindings", values: ["id": .text(UUID().uuidString), "result_id": .text(r.resultID)]) == false)
        #expect(try await gate.permitsOutbound(table: "kg_fact_canonical_values", values: ["fact_id": .text(UUID().uuidString)]) == false)
        #expect(try await gate.permitsOutbound(table: "derivation_work_claims", values: ["source_id": .text(unknown)]) == false)
    }

    @Test func currentGrantDenialOverridesEligibleTierAndTombstonesStillPropagate() async throws {
        actor Grant { var granted = true; func revoke() { granted = false } }
        let grant = Grant(), s = try await storage()
        let gate = DerivationSyncStorage(wrapping: s) { _, _ in await grant.granted }
        let id = try await source(s, tier: 16), r = try result(id)
        try await DerivationStore(storage: s).stage(r)
        let row = try await stored(s, table: "derivation_results", id: r.resultID)
        var manifest = SyncManifest(kitID: "test", schemaVersion: 1, zoneIdentifier: "test", tables: [])
        manifest.outboundAuthorizer = gate
        let cached = record(row, table: "derivation_results", id: r.resultID)
        #expect(try await manifest.authorizeOutbound(cached).values != nil)
        await grant.revoke()
        let denied = try await manifest.authorizeOutbound(cached)
        #expect(denied.values == nil); #expect(denied.syncDeleted == true)
        #expect(try await manifest.authorizeOutbound(denied).event == .delete)
        #expect(try await gate.permitsOutbound(table: "model_provider_registrations", values: [:]))
    }
}
