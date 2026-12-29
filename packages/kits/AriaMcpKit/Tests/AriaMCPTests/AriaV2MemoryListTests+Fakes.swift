// AriaV2MemoryListTests+Fakes.swift: the snapshot provider double the memory-list tests drive.
import CryptoKit
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKitInMemory
import PersistenceKit
import Testing
@testable import AriaMCP

extension AriaV2MemoryListTests {
    actor FakeSnapshotProvider: AriaV2MemoryListSnapshotProvider {
        private(set) var calls = 0
        private var snapshot: AriaV2MemoryListSnapshot?
        private let error: InventorySnapshotError?

        init(snapshot: AriaV2MemoryListSnapshot) {
            self.snapshot = snapshot
            error = nil
        }

        init(error: InventorySnapshotError) {
            snapshot = nil
            self.error = error
        }

        func replace(_ snapshot: AriaV2MemoryListSnapshot) { self.snapshot = snapshot }

        func immutableAuthorizedSnapshot(
            estateID: UUID,
            wing: String,
            room: String?,
            filter: String?,
            authorization: AriaV2MemoryListAuthorization
        ) async throws -> AriaV2MemoryListSnapshot {
            calls += 1
            _ = (estateID, wing, room, filter, authorization)
            if let error { throw error }
            return snapshot!
        }
    }
}
