// AdmissionOpenSeamFixtures.swift
// AdmissionOpenTests setup: the counter and flag the seams and callbacks raise.

import CryptoKit
import Foundation
import PersistenceKit
@testable import PersistenceKitSQLite
import PersistenceKitSQLiteConfig
import PersistenceKitTestSupport
import SQLCipher
import SubstrateTypes
import Testing

/// A count a synchronous `@Sendable` seam (`SQLiteOpenStepSeams`) can raise.
final class AdmissionOpenCounter: @unchecked Sendable {
    private let lock = NSLock()
    private var count = 0

    /// Adds one and returns the new count.
    @discardableResult func increment() -> Int {
        lock.withLock {
            count += 1
            return count
        }
    }

    /// The count so far.
    var value: Int { lock.withLock { count } }
}

// MARK: - Concurrency seams

/// A flag one task sets and another reads.
actor Flag {
    private(set) var isSet = false
    func set() { isSet = true }
}
