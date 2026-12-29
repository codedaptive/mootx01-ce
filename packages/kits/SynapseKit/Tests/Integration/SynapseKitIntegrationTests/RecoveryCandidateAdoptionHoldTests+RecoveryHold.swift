// RecoveryCandidateAdoptionHoldTests+RecoveryHold.swift
//
// The one-shot hold of RecoveryCandidateAdoptionHoldTests (RecoveryCandidateAdoptionHoldTests.swift).

import Foundation
import Synchronization
import Testing
import EngramLib
import PersistenceKit
import PersistenceKitInMemory
@testable import SynapseKit

/// `settled` opens on whichever comes first: the hold is reached, or the query
/// returns. A hold that never pauses lets the query return, so the test fails at
/// an assertion instead of waiting forever.
final class RecoveryHold: Sendable {
    let settled = Latch()
    let reached = Mutex(false)
    private let released = Latch()

    func arriveOnce() async {
        let first = reached.withLock { reached in
            if reached { return false }
            reached = true
            return true
        }
        guard first else { return }
        settled.open()
        await released.wait()
    }

    func release() { released.open() }
}
