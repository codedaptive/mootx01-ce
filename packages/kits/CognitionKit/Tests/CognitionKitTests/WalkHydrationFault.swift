// WalkHydrationFault.swift
//
// The fault DeclaredReadRefusalTests injects at ConnectedRecall's walk-only
// hydration read.

import Foundation
import PersistenceKit

/// Fails the first `"drawers"` query that follows the first `"associations"`
/// query, and records that it did. ConnectedRecall reads `"associations"` once,
/// through `kit.recallAssociations`, after anchor recall and before the walk.
/// The next `"drawers"` read is therefore the walk-only hydration. The shape is
/// GeniusLocusKit's test helper `NthQueryFaultingStorage`; that helper lives in
/// another package's test target, so it is copied here, and the transaction
/// decorator is local because this test target does not link
/// PersistenceKitTestSupport.
final class WalkHydrationFault: @unchecked Sendable {
    private let lock = NSLock()
    private var associationsSeen = false
    private var firedCount = 0

    /// The error thrown at the faulted read.
    static let error = StorageError.backendUnavailable(reason: "INJECTED_WALK_HYDRATION_FAULT")

    /// How many reads the fault failed. One when it fired as intended.
    var fired: Int {
        lock.lock()
        defer { lock.unlock() }
        return firedCount
    }

    /// Records a query on `table`; returns the error when this query must fail.
    func tick(table: String) -> StorageError? {
        lock.lock()
        defer { lock.unlock() }
        if table == "associations" {
            associationsSeen = true
            return nil
        }
        guard table == "drawers", associationsSeen, firedCount == 0 else { return nil }
        firedCount += 1
        return Self.error
    }
}
