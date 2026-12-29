// EpochFence+CloudKitErrors.swift
//
// The CloudKit error-code checks EpochFence.heartbeat uses to tell a CAS loss from a transport failure.

import Foundation
import CloudKit

extension EpochFence {

    /// Return whether a CloudKit or NSError value has the requested code.
    static func isCloudKitError(
        _ error: any Error,
        code: CKError.Code
    ) -> Bool {
        let nsError = error as NSError
        return nsError.domain == CKErrorDomain && nsError.code == code.rawValue
    }

    /// Return whether `error` is a CAS conflict for the requested record.
    static func isServerRecordChanged(
        _ error: any Error,
        recordID: CKRecord.ID
    ) -> Bool {
        if isCloudKitError(error, code: .serverRecordChanged) {
            return true
        }
        let nsError = error as NSError
        guard isCloudKitError(error, code: .partialFailure),
              let partialErrors = nsError.userInfo[CKPartialErrorsByItemIDKey]
                as? [AnyHashable: any Error],
              let recordError = partialErrors[recordID]
        else {
            return false
        }
        return isCloudKitError(recordError, code: .serverRecordChanged)
    }
}
