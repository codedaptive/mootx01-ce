// CKErrorClass+ClassifyCKError.swift
//
// The classification table from CKError.Code to a transport-response posture.
// Over 150 lines: it is one exhaustive switch, kept whole as the single auditable table.

import CloudKit
import Foundation

// MARK: - Classification

public extension CKErrorClass {

    /// Classify a `CKError` into a transport-response posture.
    ///
    /// Exhaustive over the known `CKError.Code` values. `@unknown default` covers
    /// codes that later SDKs add.
    static func classify(_ ckError: CKError) -> CKErrorClass {
        // The server-suggested minimum wait (CloudKit sets it on .requestRateLimited
        // and similar). It is honoured as given so retries do not stampede a
        // rate-limited server.
        let suggestedDelay: TimeInterval? = ckError.retryAfterSeconds

        switch ckError.code {

        // ── retryableBackoff ──────────────────────────────────────────────────
        // WHY: These codes represent transient states the server expects to resolve
        // on its own. Retrying without delay (except where a suggested delay is
        // provided) will produce the same outcome.

        case .requestRateLimited:
            // WHY: Server is rate-limiting this client. retryAfterSeconds is set and
            // must be honoured to avoid being blocked further.
            return .retryableBackoff(retryAfter: suggestedDelay)

        case .serviceUnavailable:
            // WHY: CloudKit temporarily unavailable (maintenance or outage).
            return .retryableBackoff(retryAfter: suggestedDelay)

        case .networkUnavailable, .networkFailure:
            // WHY: Device is offline or the network call failed. Retry when
            // connectivity is restored; no server-suggested delay.
            return .retryableBackoff(retryAfter: nil)

        case .serverResponseLost:
            // WHY: The network request was sent but the response was lost. The
            // record may or may not have been saved; retrying with savePolicy
            // .changedKeys is idempotent so this is safe.
            return .retryableBackoff(retryAfter: nil)

        case .zoneBusy:
            // WHY: The target zone is temporarily busy. Back off.
            return .retryableBackoff(retryAfter: suggestedDelay)

        case .permissionFailure, .notAuthenticated:
            // WHY: User is not signed in or has revoked permission. Retryable
            // when the user signs back in; no server-suggested delay.
            return .retryableBackoff(retryAfter: nil)

        case .unknownItem:
            // WHY: The record does not exist on the server. savePolicy .changedKeys
            // should create it on the next attempt; treat as transient.
            return .retryableBackoff(retryAfter: nil)

        case .internalError:
            // WHY: CloudKit internal error. Treat as transient; back off and retry.
            return .retryableBackoff(retryAfter: nil)

        case .partialFailure, .batchRequestFailed:
            // WHY (.batchRequestFailed): one item's failure took its batch down;
            // the items themselves are sound and the next cycle re-sends them.
            // WHY: Should not appear on a per-record result (it wraps the per-record
            // dict on the outer call). If it leaks here, treat as transient.
            return .retryableBackoff(retryAfter: nil)

        case .serverRejectedRequest:
            // WHY: Generic server rejection not covered by a more specific code.
            // Treat as transient; the server may accept on a subsequent attempt.
            return .retryableBackoff(retryAfter: nil)

        case .operationCancelled:
            // WHY: The operation was cancelled by the caller (e.g. app backgrounded).
            // The entry is still valid; retry on the next push cycle.
            return .retryableBackoff(retryAfter: nil)

        case .assetFileNotFound, .assetFileModified, .assetNotAvailable:
            // WHY (.assetNotAvailable): the asset is not yet available server-side;
            // a later fetch finds it.
            // WHY: Asset upload problems. The asset may have been modified locally;
            // a subsequent observe-and-push cycle should resolve it.
            return .retryableBackoff(retryAfter: nil)

        case .participantMayNeedVerification:
            // WHY: Sharing workflow issue. Not applicable to private-zone push but
            // treat as transient to avoid permanently parking the entry.
            return .retryableBackoff(retryAfter: nil)

        case .managedAccountRestricted, .accountTemporarilyUnavailable:
            // WHY: Account-level access issue. Transient; resolved by account state change.
            return .retryableBackoff(retryAfter: nil)

        case .resultsTruncated:
            // WHY: Not a push error. Treat as transient.
            return .retryableBackoff(retryAfter: nil)

        // ── reclaim ───────────────────────────────────────────────────────────
        // WHY: These errors indicate a required precondition (zone existence or
        // token validity) has been lost. Retrying without re-establishing the
        // precondition loops forever at the same error.

        case .zoneNotFound, .userDeletedZone:
            // WHY: The target private zone was deleted. It must be re-created via
            // modifyRecordZones before the next push. PushCycle logs the reclaim;
            // it does not re-create the zone.
            return .reclaim(.zoneNotFound)

        case .changeTokenExpired:
            // WHY: The server invalidated the change token (zone history truncated or
            // token too old). PullCycle.swift clears the token and re-pulls from scratch.
            return .reclaim(.changeTokenExpired)

        // ── conflict ──────────────────────────────────────────────────────────
        // WHY: The server holds a newer version of this record. We cannot push
        // our version without first reconciling. The pull cycle's LWW gate handles
        // the reconciliation; the outbox entry either becomes stale or stays live.

        case .serverRecordChanged:
            // WHY: Server version is newer than our CKRecord's base anchor. Increment
            // retry_count; pull cycle resolves via LWW on the next pull attempt.
            return .conflict

        // ── permanent ─────────────────────────────────────────────────────────
        // WHY: These errors indicate the record cannot be pushed in its current
        // form regardless of the number of retries. Parking the entry prevents
        // wasting push cycles and delaying other entries.

        case .quotaExceeded:
            // WHY: User's iCloud storage is full. No amount of retrying helps
            // until the user frees space. Surface via diagnostics.
            return .permanent(.quotaExceeded)

        case .limitExceeded:
            // WHY: Record exceeds CloudKit's per-record size limit (~1 MB).
            // Must reduce the payload (column projection, splitting) before pushing.
            return .permanent(.recordSizeLimitExceeded)

        case .badContainer, .badDatabase, .invalidArguments:
            // WHY: Programming / configuration error in the caller. Park so the
            // developer sees these in diagnostics without infinite retry loops.
            return .permanent(.other(ckError.code))

        case .constraintViolation:
            // WHY: Unique constraint violation. Permanent without a schema change.
            return .permanent(.other(ckError.code))

        case .incompatibleVersion:
            // WHY: App schema version mismatch with server. Park until migrated.
            return .permanent(.other(ckError.code))

        case .missingEntitlement:
            // WHY: CloudKit entitlement missing from the app bundle. Configuration
            // error; no retry will fix it.
            return .permanent(.other(ckError.code))

        case .alreadyShared, .tooManyParticipants, .referenceViolation, .participantAlreadyInvited:
            // WHY: Sharing / collaboration constraints. Not applicable to the private
            // database push path but classified for completeness. Park to avoid loops.
            return .permanent(.other(ckError.code))

        @unknown default:
            // WHY: A CKError code added in a future OS SDK. Treat as retryable, so
            // entries are not parked for errors this code does not yet understand.
            return .retryableBackoff(retryAfter: nil)
        }
    }
}
