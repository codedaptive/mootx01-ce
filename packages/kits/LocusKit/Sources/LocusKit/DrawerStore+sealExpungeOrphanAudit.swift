// DrawerStore+sealExpungeOrphanAudit.swift
//
// `sealExpungeOrphanAudit`: Seal a cross-kit-orphan audit event for a partially-completed expunge.

import Foundation
import CryptoKit
import MootProductIdentity
import OSLog
import IntellectusLib
import SubstrateKernel
import SubstrateLib
import SubstrateTypes
import PersistenceKit

extension DrawerStore {
    /// Seal a cross-kit-orphan audit event for a partially-completed expunge.
    ///
    /// Called by GLK's `GeniusLocusKit.expunge` when the storage half (step 1)
    /// succeeded but the cross-kit vector delete (step 2) failed. The row is
    /// already tombstoned and its content is zeroed; this method writes an
    /// honest audit record that the fact-of-expunge at the storage layer is
    /// preserved (spec I-6) while making the partial outcome detectable.
    ///
    /// The audit event uses verb `"expungeOrphan"` — distinct from the success
    /// verb `"tombstone"`, but both bridge to `UnifiedAuditVerb.expunge` in the
    /// GLK unified log (AuditBridge). A consumer that needs to distinguish
    /// a clean expunge from an orphan case must read the substrate audit trail
    /// directly (verb string is `"expungeOrphan"`) rather than the unified log.
    ///
    /// Unlike `sealExpungeAudit(_:)`, the bitmaps in the orphan event match
    /// the post-tombstone state (same as the success event) — the storage
    /// mutation DID occur. The only difference is the verb string, which
    /// signals to audit consumers that the cross-kit delete did not complete.
    ///
    /// Deterministic: the caller threads the same `now` the verb received;
    /// never calls Date() here.
    ///
    /// The eventID is a random UUID (`AuditEvent(eventID: UUID())`, the
    /// initializer default), not the content-ID hash the Rust port derives with
    /// `audit_gate::content_id`, so the two ports' IDs differ for the same event.
    /// That is accepted: both ports write the event to their own substrate, and
    /// the unified log does not expose `eventID`. A SHA-256 content-ID derivation
    /// is needed only if orphan events are federated cross-port.
    public func sealExpungeOrphanAudit(
        drawerId: String,
        successEvent: AuditEvent,
        changedBy: String,
        now: Date
    ) async throws {
        let nowMillis = EpochMillis.from(now)
        let stamp = try hlc.stamp(now: nowMillis)
        // Construct the orphan event from the success event's fields,
        // replacing only the verb and the HLC (new stamp so the orphan
        // event sorts after the success-event's HLC would have).
        let orphanEvent = AuditEvent(
            estateUuid: successEvent.estateUuid,
            rowId: successEvent.rowId,
            hlc: stamp,
            verb: "expungeOrphan",
            beforeBitmaps: successEvent.beforeBitmaps,
            afterBitmaps: successEvent.afterBitmaps,
            beforeLatticeAnchor: successEvent.beforeLatticeAnchor,
            afterLatticeAnchor: successEvent.afterLatticeAnchor,
            actor: changedBy
        )
        try await storage.auditLog.append(orphanEvent)
    }
}
