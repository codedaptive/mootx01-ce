// SharedStoreRegistryTests+Fixtures.swift: the in-memory storage maker and the start gate.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitInMemory
@testable import SynapseKit

extension SharedStoreRegistryTests {
    func inMemory() -> InMemoryStorage {
        InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
    }

    /// Releases a fixed number of tasks together: each task suspends in
    /// `arriveAndWait()` until the last one arrives, so the openers reach
    /// `shared(for:)` at the same time rather than one after another as the
    /// task group schedules them. Twin of the Rust test's `std::sync::Barrier`.
    actor StartGate {
        private let parties: Int
        private var arrived = 0
        private var waiting: [CheckedContinuation<Void, Never>] = []

        init(parties: Int) { self.parties = parties }

        func arriveAndWait() async {
            arrived += 1
            if arrived == parties {
                for continuation in waiting { continuation.resume() }
                waiting.removeAll()
                return
            }
            await withCheckedContinuation { waiting.append($0) }
        }
    }
}
