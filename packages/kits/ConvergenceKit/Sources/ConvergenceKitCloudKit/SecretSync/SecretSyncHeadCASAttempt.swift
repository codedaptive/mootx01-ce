// SecretSyncHeadCASAttempt.swift
//
// The outcome of one SecretSyncHeadCAS.attempt: advanced, or stale with
// the current head.

import ConvergenceKit

enum SecretSyncHeadCASAttempt: Sendable {
    case advanced(SecretPolicyStoreHead)
    case stale(SecretPolicyStoreHead?)
}
