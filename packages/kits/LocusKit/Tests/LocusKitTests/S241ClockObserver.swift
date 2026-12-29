// S241ClockObserver.swift: the clock-recording observer for S241ProposalFilingTests, with its session (the session exists only for this observer, so the two stay together).

import Foundation
import PersistenceKit
import Testing
@testable import LocusKit

/// Records the clock each source-mutation session is handed, for the clock test.
final class S241ClockObserver: DrawerSourceMutationObserver, @unchecked Sendable {
    private let lock = NSLock()
    private var observed: [Date] = []
    private var finished: [Date] = []

    func makeSession() -> any DrawerSourceMutationSession { S241ClockSession(owner: self) }

    func noteObserve(_ now: Date) {
        lock.lock(); defer { lock.unlock() }
        observed.append(now)
    }

    func noteFinish(_ now: Date) {
        lock.lock(); defer { lock.unlock() }
        finished.append(now)
    }

    var observes: [Date] {
        lock.lock(); defer { lock.unlock() }
        return observed
    }

    var finishes: [Date] {
        lock.lock(); defer { lock.unlock() }
        return finished
    }
}

private struct S241ClockSession: DrawerSourceMutationSession {
    let owner: S241ClockObserver

    func observe(before: StorageRow?, after: StorageRow?, rows: any RowStore, now: Date) async throws {
        owner.noteObserve(now)
    }

    func finish(rows: any RowStore, now: Date) async throws {
        owner.noteFinish(now)
    }
}
