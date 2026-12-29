// SQLiteInitSeamForwardErrorFixtures.swift
// SQLiteInitSeamForwardTests setup: the probe error and the first-run-refusal initialiser.

import Foundation
import Synchronization
import Testing
import SQLCipher
import PersistenceKit
import PersistenceKitTestSupport
import PersistenceKitSQLiteTestSupport
@testable import PersistenceKitSQLite

/// The error the rethrow vectors throw. Equatable, so a test compares it exactly.
struct ScopeProbeError: Error, Equatable {}

/// Runs the initialiser for vector V2. The first call returns 21 and every later call
/// returns 0, so a second run of the initialiser would show as a successful open.
final class FirstRunRefusal: Sendable {
    private let calls = Mutex(0)

    /// 21 on the first call, 0 on every later call.
    func next() -> Int32 {
        calls.withLock { count -> Int32 in
            count += 1
            return count == 1 ? 21 : 0
        }
    }
}
