// isConstraintViolation.swift
//
// Shared by the erasure gates that expect an inbound row to be refused.

import PersistenceKit

/// Whether `error` is `StorageError.constraintViolation`, whatever its detail text.
func isConstraintViolation(_ error: (any Error)?) -> Bool {
    if case .constraintViolation? = error as? StorageError { return true }
    return false
}
