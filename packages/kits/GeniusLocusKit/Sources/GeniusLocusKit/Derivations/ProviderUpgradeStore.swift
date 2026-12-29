import Foundation
import QueueKit
import SubstrateTypes

/// Opaque local QueueKit checkpoints, not a new schema or a synchronized job queue.
public struct ProviderUpgradeStore {
    let checkpoints: QueueCheckpointStore
    static let stream = StreamID(rawValue: "provider-upgrades-v1")
    public init(checkpoints: QueueCheckpointStore) { self.checkpoints = checkpoints }
    public func ticket(id: String) async throws -> ProviderUpgradeTicket? {
        try await checkpoints.read(id: JobID(rawValue: String(id.prefix(32))), stream: Self.stream)
            .map { try JSONDecoder().decode(ProviderUpgradeTicket.self, from: $0) }
    }
    public func enqueue(_ ticket: ProviderUpgradeTicket, now: Int64) async throws -> ProviderUpgradeTicket {
        _ = try await checkpoints.compareAndSwap(id: JobID(rawValue: String(ticket.id.prefix(32))), stream: Self.stream,
            expected: nil, payload: JSONEncoder().encode(ticket), stamp: HLC(physicalTime: now, logicalCount: 0, nodeID: 0))
        let key = JobID(rawValue: String(ticket.id.prefix(32)))
        guard let previous = try await checkpoints.read(id: key, stream: Self.stream) else {
            throw DerivationStoreError.invalid("provider upgrade checkpoint disappeared")
        }
        let stored = try JSONDecoder().decode(ProviderUpgradeTicket.self, from: previous)
        guard stored.id == ticket.id else { throw DerivationStoreError.invalid("provider upgrade checkpoint identity changed") }
        if stored.state == .pending && stored.targetProfile != ticket.targetProfile {
            let updated = try ProviderUpgradeTicket(workKey: stored.workKey, previousResultID: stored.previousResultID,
                targetProfile: ticket.targetProfile, firstOwedAt: stored.firstOwedAt)
            _ = try await checkpoints.compareAndSwap(id: key, stream: Self.stream, expected: previous,
                payload: JSONEncoder().encode(updated), stamp: HLC(physicalTime: now, logicalCount: 0, nodeID: 0))
            return try await self.ticket(id: ticket.id) ?? stored
        }
        return stored
    }
    public func finish(id: String, state: ProviderUpgradeState, now: Int64) async throws {
        guard state != .pending else { throw DerivationStoreError.invalid("upgrade finish requires terminal state") }
        let key = JobID(rawValue: String(id.prefix(32)))
        guard let previous = try await checkpoints.read(id: key, stream: Self.stream) else { return }
        var ticket = try JSONDecoder().decode(ProviderUpgradeTicket.self, from: previous)
        guard ticket.id == id else { throw DerivationStoreError.invalid("provider upgrade identity mismatch") }
        guard ticket.state == .pending else { return }
        ticket.state = state
        _ = try await checkpoints.compareAndSwap(id: key, stream: Self.stream, expected: previous,
            payload: JSONEncoder().encode(ticket), stamp: HLC(physicalTime: now, logicalCount: 0, nodeID: 0))
    }
    func slice(policy: ProviderUpgradePolicy, taskID: String, limit: Int, now: Int64) async throws -> [WorkKey] {
        guard !policy.workKeys.isEmpty, limit > 0 else { return [] }
        let stream = StreamID(rawValue: "provider-upgrade-cursors-v1")
        let digest = DerivationIdentity.digest(namespace: "moot.provider-upgrade-cursor.v1", canonicalData: Data(taskID.utf8))
        let id = JobID(rawValue: String(digest.prefix(32)))
        let previous = try await checkpoints.read(id: id, stream: stream)
        let offset = (try previous.map { try JSONDecoder().decode(Int.self, from: $0) } ?? 0) % policy.workKeys.count
        let count = min(limit, policy.maximumSourcesPerBatch, policy.workKeys.count)
        let selected = (0..<count).map { policy.workKeys[(max(0, offset) + $0) % policy.workKeys.count] }
        _ = try await checkpoints.compareAndSwap(id: id, stream: stream, expected: previous,
            payload: JSONEncoder().encode((max(0, offset) + count) % policy.workKeys.count),
            stamp: HLC(physicalTime: now, logicalCount: 0, nodeID: 0))
        return selected
    }
}
