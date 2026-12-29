import Foundation
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit

extension CascadeRollbackTests {
    private func namedRefusal(_ backend: String, state: State = .pending,
                              absent: Bool = false, mismatch: Bool = false,
                              batch: Bool = false) async throws {
        let base = storage(backend)
        let estate = try await Estate.create(storage: base, owner: OwnerCredentials(ownerIdentifier: "cascade-owner"),
                                             now: TestInstant.now)
        let old = try await estate.capture(frame("refusal predecessor", lineage: UUID()), now: Date(timeIntervalSince1970: 1_700_000_000))
        try await setState(state, drawer: old, storage: base)
        let target = absent ? UUID().uuidString : old.id
        let input = namedFrame(target, lineage: mismatch ? UUID() : nil)
        let earlierHead: Drawer?
        if batch {
            earlierHead = try await estate.capture(frame("earlier active head", lineage: UUID()), now: Date(timeIntervalSince1970: 1_700_000_000))
        } else {
            earlierHead = nil
        }
        let expected: ExpectedRefusal
        if absent {
            expected = .drawerNotFound(id: target)
        } else if mismatch {
            expected = .invalidContent(reason: "lineage")
        } else {
            // Pending pins the full gate text; the other states pin the gate sentinel.
            let reason = state == .pending
                ? "illegal state transition: pending --supersede-->"
                : "illegal state transition:"
            expected = .supersedeRefused(from: state.rawValue, reason: reason)
        }
        try await assertRollback(estate, storage: base, backend: backend, expected: expected) {
            if batch {
                // First item succeeds and flips an active head before the second refuses.
                let first = namedFrame(try #require(earlierHead).id)
                _ = try await estate.captureBatch([first, input], now: Date(timeIntervalSince1970: 1_700_000_000))
            } else {
                _ = try await estate.capture(input, now: Date(timeIntervalSince1970: 1_700_000_000))
            }
        }
    }

    @Test("capture_named_pending_refuses", arguments: ["InMemory", "SQLite"])
    func capture_named_pending_refuses(_ backend: String) async throws {
        try await namedRefusal(backend)
    }
    @Test("capture_named_absent_refuses", arguments: ["InMemory", "SQLite"])
    func capture_named_absent_refuses(_ backend: String) async throws {
        try await namedRefusal(backend, absent: true)
    }
    @Test("capture_named_lineage_mismatch_refuses", arguments: ["InMemory", "SQLite"])
    func capture_named_lineage_mismatch_refuses(_ backend: String) async throws {
        try await namedRefusal(backend, state: .active, mismatch: true)
    }
    @Test("capture_named_other_states_refuse", arguments: ["InMemory", "SQLite"])
    func capture_named_other_states_refuse(_ backend: String) async throws {
        for state in [State.superseded, .decayed, .withdrawn, .expired, .rejected, .tombstoned] {
            try await namedRefusal(backend, state: state)
        }
    }
    @Test("capture_batch_named_refusal_rolls_back", arguments: ["InMemory", "SQLite"])
    func capture_batch_named_refusal_rolls_back(_ backend: String) async throws {
        try await namedRefusal(backend, batch: true)
    }
}
