import Foundation
import PersistenceKit
import SubstrateTypes

/// GLK-owned durable coordination rows. The caller opens this schema alongside
/// the estate composite schema before activating cross-device execution.
public actor PreferredWorkerStore {
    public static let schemaDeclaration = SchemaDeclaration(kitID: "GeniusLocusKitPreferredWorker", version: 1,
        tables: [
            TableDeclaration(name: "model_provider_registrations", columns: [
                .text("id"), .text("device_id"), .text("task_id"), .int("expires_at"),
                .blob("payload"), .blob("record_revision")], primaryKey: ["id"]),
            TableDeclaration(name: "derivation_work_claims", columns: [
                .text("id"), .text("work_key_digest"), .text("source_id"), .text("device_id"),
                .int("expires_at"), .blob("payload"), .blob("record_revision")], primaryKey: ["id"])
        ])
    private let storage: any Storage
    public init(storage: any Storage) { self.storage = storage }

    public func register(_ value: ProviderRegistration, now: Int64, policy: CoordinationPolicy = .init()) async throws {
        guard policy.isValid, now >= 0, now <= Int64.max - 31 * 86_400_000, UUID(uuidString: value.id) != nil, !value.deviceID.isEmpty, !value.taskID.isEmpty,
              !value.packageID.isEmpty, !value.providerRecipeID.isEmpty, !value.qualityProfileID.isEmpty,
              !value.authorizedScopeRef.isEmpty, !value.languageSet.isEmpty,
              value.issuedAt <= now + policy.futureSkewMillis, value.expiresAt > now,
              value.issuedAt >= 0, value.expiresAt <= value.issuedAt + policy.registrationMaxAgeMillis else {
            throw DerivationStoreError.invalid("invalid provider registration")
        }
        try await upsert(table: "model_provider_registrations", id: value.id, fields: [
            "device_id": .text(value.deviceID), "task_id": .text(value.taskID),
            "expires_at": .int(value.expiresAt), "payload": .blob(try JSONEncoder().encode(value)),
            "record_revision": .blob(try JSONEncoder().encode(value.recordRevision))])
    }

    public func registrations(taskID: String) async throws -> [ProviderRegistration] {
        let rows = try await storage.rowStore.query(table: "model_provider_registrations",
            where: .eq(Column(table: "model_provider_registrations", name: "task_id"), .text(taskID)), orderBy: [], limit: nil, offset: nil)
        return try rows.compactMap { row in
            guard case .blob(let bytes)? = row.values["payload"] else { return nil }
            return try JSONDecoder().decode(ProviderRegistration.self, from: bytes)
        }
    }

    public func claims(workKey: WorkKey) async throws -> [WorkClaim] {
        let rows = try await storage.rowStore.query(table: "derivation_work_claims",
            where: .eq(Column(table: "derivation_work_claims", name: "work_key_digest"), .text(try workKey.digest())),
            orderBy: [], limit: nil, offset: nil)
        return try rows.compactMap { row in
            guard case .blob(let bytes)? = row.values["payload"] else { return nil }
            return try JSONDecoder().decode(WorkClaim.self, from: bytes)
        }
    }

    public func claim(workKey: WorkKey, decision: PreferredWorkerDecision, localDeviceID: String,
        now: Int64, policy: CoordinationPolicy = .init()) async throws -> WorkClaim? {
        guard policy.isValid, now >= 0, now <= Int64.max - 31 * 86_400_000,
              decision.execution == .local, decision.selectedDeviceID == localDeviceID,
              let registrationID = decision.registrationID else { return nil }
        let digest = try workKey.digest()
        let id = try DerivationIdentity.resultID(digest: DerivationIdentity.digest(
            namespace: "moot.work-claim.v1", canonicalData: Data("\(digest)|\(localDeviceID)".utf8)))
        let existing = try await claims(workKey: workKey)
            .filter { $0.expiresAt > now && $0.issuedAt <= now + policy.futureSkewMillis }
            .sorted { $0.id < $1.id }
        if existing.contains(where: { $0.deviceID != localDeviceID }) { return nil }
        if let held = existing.first(where: { $0.deviceID == localDeviceID && $0.registrationID == registrationID }),
           held.expiresAt - now > policy.renewBeforeExpiryMillis { return held }
        let value = WorkClaim(id: id, sourceID: workKey.sourceRevision.sourceID, workKeyDigest: digest, deviceID: localDeviceID,
            registrationID: registrationID, selectionPolicyRevision: policy.revision,
            issuedAt: existing.first(where: { $0.deviceID == localDeviceID })?.issuedAt ?? now, expiresAt: now + policy.claimDurationMillis,
            recordRevision: HLC(physicalTime: now, logicalCount: 0, nodeID: 0))
        try await upsert(table: "derivation_work_claims", id: id, fields: [
            "work_key_digest": .text(digest), "source_id": .text(workKey.sourceRevision.sourceID), "device_id": .text(localDeviceID),
            "expires_at": .int(value.expiresAt), "payload": .blob(try JSONEncoder().encode(value)),
            "record_revision": .blob(try JSONEncoder().encode(value.recordRevision))])
        return value
    }

    private func upsert(table: String, id: String, fields: [String: TypedValue]) async throws {
        let values = fields.merging(["id": .text(id)]) { _, new in new }
        try await storage.transaction(isolation: .serializable) { transaction in
            _ = try await transaction.rowStore.upsert(table: table, values: values, conflictColumns: ["id"])
        }
    }
}
