// ZonePushProof.swift
//
// Exact-batch push proof API for ConvergenceKitCloudKit.
//
// PURPOSE:
// Enables a downstream consumer (e.g. Fulcrum's dark-cutover driver) to push
// an explicit, prepared batch of records and tombstone deletes, then receive a
// typed proof of what actually happened — with no fabricated receipts and no
// silent partial-failure promotion to batch success.
//
// SAVE POLICY DECISION (changedKeys):
//    We use `.changedKeys` (unconditional upsert) rather than
//    `.ifServerRecordUnchanged` for the following reasons:
//
//    1. IDEMPOTENCY: Retrying the same batch is safe under `.changedKeys`
//       because the engine uses LWW (Last Writer Wins by HLC). Pushing a record
//       with the same HLC as the current server record is a no-op or an exact
//       overwrite — either way, the server state converges to the same value.
//       Under `.ifServerRecordUnchanged`, a retry would fail with
//       serverRecordChanged unless the caller pre-fetches fresh change tags,
//       breaking the idempotency contract.
//
//    2. CONSISTENCY WITH ENGINE: PushCycle (the engine's own push path) also
//       uses `.changedKeys`. Using a different policy here would create two
//       incompatible push semantics for the same zone.
//
//    3. BATCH PROOF CONTRACT: The caller supplies an exact prepared batch; the
//       proof reports what each record's outcome was. Conditional semantics
//       (`.ifServerRecordUnchanged`) would require the caller to embed change
//       tags in their prepared CKRecords, coupling them to a prior fetch — that
//       is a different API (CAS batch push), not a dark-cutover bulk push.
//
// ATOMICALLY: true.
//    We pass `atomically: true` to request batch atomicity from the protocol.
//    CloudKit's `CKModifyRecordsOperation` with `isAtomic = true` either
//    commits all records in the batch or rolls back all of them on error. Under
//    the `CloudKitDatabaseProtocol` seam, fakes are free to honor or ignore the
//    flag — the flag is a request, not a guarantee when the underlying transport
//    is a fake. The proof always reports per-record outcomes from whatever the
//    protocol returned; callers must not assume atomicity was honored without
//    examining the partial-failure summary.
//
// TRUTHFULNESS INVARIANTS:
//    - Every returned HLC is decoded from the CKRecord the protocol returned in
//      saveResults — never fabricated from the input record.
//    - Partial failure is surfaced explicitly: a proof where any record failed
//      will have partialFailureSummary != nil and batchSuccess == false.
//    - Result/batch mismatch (a record in results but not in the batch, or a
//      batch record missing from results) throws ZonePushProofError.resultMismatch.
//    - The batch fingerprint is echoed unchanged — the caller can verify the
//      proof corresponds to the batch they submitted.

import Foundation
import CloudKit
import ConvergenceKit
import SubstrateTypes

// MARK: - ZonePushProof

/// Typed proof of what happened when a prepared batch was pushed via
/// `CloudKitDatabaseProtocol.modifyRecords`.
///
/// Every field is derived from the protocol's actual response — no fabrication.
/// See ZonePushProof.swift header for the design decisions governing save policy,
/// atomicity, and the partial-failure contract.
public struct ZonePushProof: Sendable {

    /// Per-record push outcomes, keyed by recordName (UUID string).
    ///
    /// Includes both save and delete outcomes. Each value is derived from the
    /// protocol's `saveResults` or `deleteResults` — never from the input records.
    public let recordOutcomes: [String: ZoneRecordPushOutcome]

    /// Maximum HLC over successfully saved records.
    ///
    /// Derived from representation-aware decode of the CKRecords returned by the
    /// protocol in `saveResults`. If no records succeeded, this is `HLC.zero`.
    ///
    /// LEGACYPACKED NOTE: under .legacyPacked, the decoded HLC reflects 48/12/4
    /// truncated magnitudes. Under .fullWidthV2, the HLC is exact.
    public let successHLCFloor: HLC

    /// The caller-supplied batch fingerprint, echoed byte-for-byte.
    ///
    /// The caller uses this to verify that the proof corresponds to the batch
    /// they submitted (e.g. a SHA-256 digest of the serialised batch contents).
    /// The proof API does not inspect or validate the fingerprint; it is opaque data.
    public let batchFingerprint: Data

    /// Partial failure summary. Non-nil when at least one record or delete failed.
    ///
    /// Callers must check this before treating the proof as a batch success.
    /// A partial failure leaves the zone in an intermediate state; the caller is
    /// responsible for deciding whether to retry the failing records.
    public let partialFailureSummary: ZonePartialFailureSummary?

    public init(
        recordOutcomes: [String: ZoneRecordPushOutcome],
        successHLCFloor: HLC,
        batchFingerprint: Data,
        partialFailureSummary: ZonePartialFailureSummary?
    ) {
        self.recordOutcomes = recordOutcomes
        self.successHLCFloor = successHLCFloor
        self.batchFingerprint = batchFingerprint
        self.partialFailureSummary = partialFailureSummary
    }

    /// True only when every record in the batch succeeded (no partial failures).
    public var batchSuccess: Bool {
        partialFailureSummary == nil
    }
}
