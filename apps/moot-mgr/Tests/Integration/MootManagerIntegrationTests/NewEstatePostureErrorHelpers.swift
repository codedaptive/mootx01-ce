// NewEstatePostureErrorHelpers.swift
//
// Error helpers of the new-estate posture suites.

#if canImport(Security)
import Testing
import Foundation
import Synchronization
@testable import MootManager
@testable import MootManagerTestSupport
@_spi(Testing) import GeniusLocusKit
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitSQLiteTestSupport

// MARK: - Error helpers

/// The error `body` threw, or nil when it returned normally.
func thrownError(_ body: () async throws -> Void) async -> Error? {
    do {
        try await body()
        return nil
    } catch {
        return error
    }
}

/// True when `error` is the key-unavailable refusal (contract K).
func isKeyUnavailable(_ error: Error?) -> Bool {
    guard let admin = error as? AdminError, case .estateKeyUnavailable = admin else { return false }
    return true
}

#endif
