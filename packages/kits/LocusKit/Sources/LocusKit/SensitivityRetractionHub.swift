import Foundation
import os
import MootProductIdentity
import PersistenceKit
import SubstrateTypes

// MARK: - Retraction fan-out

/// S-290: every live drawers output receives retractions, independently of its
/// event set. Before the first registration, tombstones are held in order.
final class SensitivityRetractionHub: Sendable {
    private struct State: Sendable {
        var outputs: [UUID: AsyncStream<TableChange>.Continuation] = [:]
        var held: [TableChange] = []
        var hasExisted = false
    }
    private let state = OSAllocatedUnfairLock(initialState: State())

    func register(_ output: AsyncStream<TableChange>.Continuation) -> UUID {
        let id = UUID()
        state.withLock {
            $0.outputs[id] = output
            $0.hasExisted = true
            // Registration precedes the upstream task, so held tombstones are
            // buffered first. The unbounded output has no consumer yet.
            for tombstone in $0.held { output.yield(tombstone) }
            $0.held.removeAll()
        }
        return id
    }

    func remove(_ id: UUID) {
        _ = state.withLock { $0.outputs.removeValue(forKey: id) }
    }

    func retract(table: String, rowKey: UUID) throws {
        let tombstone = TableChange(
            table: table, event: .delete, rowKey: rowKey, values: nil, origin: .local)
        try state.withLock { state in
            guard state.hasExisted else {
                state.held.append(tombstone)
                return
            }
            var delivered = false
            var dropped = false
            for (id, output) in state.outputs {
                switch output.yield(tombstone) {
                case .enqueued:
                    delivered = true
                case .dropped:
                    dropped = true
                case .terminated:
                    state.outputs.removeValue(forKey: id)
                @unknown default:
                    state.outputs.removeValue(forKey: id)
                }
            }
            // All outputs are unbounded, so dropped is unreachable in normal
            // operation; the public Swift error retains this yield mapping.
            if dropped {
                throw SensitivityRetractionError.streamDropped(table: table, rowKey: rowKey)
            }
            guard delivered else {
                throw SensitivityRetractionError.streamTerminated(table: table, rowKey: rowKey)
            }
        }
    }
}
