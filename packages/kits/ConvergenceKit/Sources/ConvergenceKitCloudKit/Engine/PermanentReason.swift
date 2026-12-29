// PermanentReason.swift
//
// The variant within CKErrorClass's `permanent` posture.

import CloudKit

/// Variant within the `permanent` posture.
public enum PermanentReason: Equatable {
    /// iCloud storage quota exceeded. The user must free storage before any new
    /// records can be pushed. The host app should surface a user-visible warning.
    case quotaExceeded

    /// The record exceeds CloudKit's per-record size limit (~1 MB). The payload
    /// must be reduced (via column projection or splitting) before it can be pushed.
    case recordSizeLimitExceeded

    /// Another per-record error code that is known to be permanent for this entry.
    /// Parking prevents infinite retry loops on programming errors or configuration
    /// problems that no number of retries will fix.
    case other(CKError.Code)
}
