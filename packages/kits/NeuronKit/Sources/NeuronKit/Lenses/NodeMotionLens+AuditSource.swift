// NodeMotionLens+AuditSource.swift
//
// The audit-source entries of `NodeMotionLens` (NodeMotionLens.swift) that the public entries delegate to.

import Foundation
import GeniusLocusKit
import SubstrateTypes

extension NodeMotionLens {
    // MARK: Audit-source entry (the public entries delegate here)

    /// The node's motion model over the audit entries `auditEntries` returns for
    /// `rowID`. The public `run(kit:handle:rowID:now:lambdaPerDay:)` passes
    /// `kit.nodeAuditEntries(for:rowID:)`; tests pass a fake, so the row-id
    /// parse and the fold run with no estate.
    /// - Throws: `MOOTx01Error.invalidRowID(rowID:)` before `auditEntries` is
    ///   called when `rowID` is not a UUID string; otherwise forwards its error.
    static func run(
        rowID: String,
        now: Date,
        lambdaPerDay: Double = defaultNodeLambda,
        auditEntries: @Sendable (String) async throws -> [UnifiedAuditEntry]
    ) async throws -> NodeMotion {
        // Reject malformed identity before calling the source so the lens owns its error contract.
        guard let uuid = UUID(uuidString: rowID) else {
            throw MOOTx01Error.invalidRowID(rowID: rowID)
        }
        let entries = try await auditEntries(rowID)
        return fold(entries: entries, rowID: uuid, now: now, lambdaPerDay: lambdaPerDay)
    }

    /// The node's anomaly verdict over the audit entries `auditEntries` returns
    /// for `rowID`, through `run(rowID:now:lambdaPerDay:auditEntries:)`. The
    /// public `anomaly(kit:handle:rowID:now:lambdaPerDay:churnThreshold:)`
    /// passes `kit.nodeAuditEntries(for:rowID:)`.
    /// - Throws: `MOOTx01Error.invalidRowID(rowID:)` for malformed UUID strings,
    ///   or the `auditEntries` error forwarded by `run`.
    static func anomaly(
        rowID: String,
        now: Date,
        lambdaPerDay: Double = defaultNodeLambda,
        churnThreshold: Double = defaultChurnThreshold,
        auditEntries: @Sendable (String) async throws -> [UnifiedAuditEntry]
    ) async throws -> NodeAnomaly {
        let motion = try await run(
            rowID: rowID, now: now, lambdaPerDay: lambdaPerDay, auditEntries: auditEntries)
        return classify(motion: motion, churnThreshold: churnThreshold)
    }
}
