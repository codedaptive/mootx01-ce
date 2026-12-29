import Foundation
import PersistenceKit

extension GrantStore {
    // MARK: - CRUD

    /// Insert a grant. The grant's `id` is the primary key; re-inserting
    /// the same id upserts.
    public func insert(_ grant: Grant) async throws {
        _ = try await storage.rowStore.upsert(
            table: "grants",
            values: try Self.row(from: grant),
            conflictColumns: ["id"]
        )
    }

    /// Test seam: upsert a raw column dictionary into the `grants` table,
    /// bypassing `row(from:)`. Used only by tests that must plant a row no
    /// normal issue path can produce — specifically a legacy `physicalDecay`
    /// mode-4 row with no `decay_*` columns, to prove it decodes rather than
    /// faults. Not part of the public contract.
    internal func rawUpsert(_ values: [String: TypedValue]) async throws {
        _ = try await storage.rowStore.upsert(
            table: "grants", values: values, conflictColumns: ["id"]
        )
    }

    // MARK: - Row mapping

    /// Encode a grant into a column dictionary. `revoked_at` is omitted
    /// at insert; it is written only by `revoke`.
    private static func row(from grant: Grant) throws -> [String: TypedValue] {
        // The exact bytes the Rust writer produces for the same grant.
        let scopeJSON = GrantWireForm.json(grant.scope)
        let lifetimeJSON = GrantWireForm.json(grant.lifetime)
        var values: [String: TypedValue] = [
            "id": .text(grant.id.uuidString),
            "grantee_id": .text(grant.granteeEstateID.uuidString),
            "scope_json": .text(scopeJSON),
            "content_level": .int(Int64(grant.contentLevel)),
            // The bare discriminant — the mode-4 decay parameters ride in the
            // dedicated `decay_*` columns, not the token.
            "custody_mode": .text(grant.custodyMode.columnToken),
            "lifetime_json": .text(lifetimeJSON),
            "reshare": .text(grant.reSharePermission.signingToken),
            "inference_budget": .float(grant.inferenceRemainingBudget),
            "issued_at": .timestamp(grant.issuedAt),
            "signature": .blob(grant.signature)
        ]
        // Mode-4 (timeAging) persists its decay policy into dedicated columns.
        // Every other mode leaves them absent (NULL on insert).
        if case .timeAging(let policy) = grant.custodyMode {
            values["decay_half_life"] = .int(Int64(policy.halfLifeSeconds))
            values["decay_started_at"] = .timestamp(policy.startedAt)
            values["decay_floor"] = .int(Int64(policy.floor))
        }
        return values
    }
}
