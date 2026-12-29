// ShadowMutationSession.swift
//
// One shadow mutation transaction's session: entry and the participant gate,
// close and drain, and the commit-effect log.

import PersistenceKit
import Synchronization

/// One lock protects session entry, close/drain and the ordered commit-effect log.
final class ShadowMutationSession: Sendable {
    @TaskLocal static var token: ShadowMutationSession?
    let controller: ShadowMutationAdmission
    private struct State {
        var closed = false
        var marker = false
        var poisoned = false
        var waiter: CheckedContinuation<Bool, Never>?
        var effects: [ShadowMutationEffect] = []
        var current: [String: ShadowMutationEpoch] = [:]
    }
    private let state = Mutex(State())

    init(controller: ShadowMutationAdmission) { self.controller = controller }

    func enter(participant: Bool, writeTable: String? = nil) throws {
        try state.withLock { s in
            let detail: String?
            if s.closed { detail = "shadow mutation session has ended" }
            else if Self.token !== self { detail = "shadow mutation session used outside its body context" }
            else if s.marker { detail = "a shadow mutation session operation is already running" }
            else if let table = writeTable, Self.owns(table) {
                detail = "write to SynapseKit table \(table) outside a participant"
            } else { detail = nil }
            if let detail {
                s.poisoned = true
                if participant { throw SynapseKitError.invalidPayload(detail) }
                if s.closed { throw StorageError.transactionEnded(detail: detail) }
                throw StorageError.transactionConflict(detail: detail)
            }
            s.marker = true
        }
    }

    func refuseParticipant(_ detail: String) throws -> Never {
        state.withLock { $0.poisoned = true }
        throw SynapseKitError.invalidPayload(detail)
    }

    func exit() {
        state.withLock { s in
            s.marker = false
            s.waiter?.resume(returning: true)
            s.waiter = nil
        }
    }

    func close(probe: (@Sendable () -> Void)?) async -> SynapseKitError? {
        let outstanding = await withCheckedContinuation { continuation in
            state.withLock { s in
                s.closed = true
                let outstanding = s.marker
                if outstanding { s.waiter = continuation }
                probe?()
                if !outstanding { continuation.resume(returning: false) }
            }
        }
        // The captured snapshot, not the marker after an operation exits, decides rollback.
        if outstanding {
            return .invalidPayload("shadow mutation transaction rolled back: a session operation was still running when the body returned")
        }
        if state.withLock({ $0.poisoned }) {
            return .invalidPayload("shadow mutation transaction rolled back: a session operation was refused")
        }
        return nil
    }

    private static func owns(_ table: String) -> Bool {
        let folded = String(decoding: table.utf8.map { (65...90).contains($0) ? $0 + 32 : $0 }, as: UTF8.self)
        return ["vectors", "vector_generations", "hnsw_graph", "vector_rep_claims"].contains(folded)
    }

    func record(_ effect: ShadowMutationEffect) {
        state.withLock { s in
            s.effects.append(effect)
            switch effect {
            case .begin(let model, let epoch), .inherit(let model, let epoch): s.current[model] = epoch
            case .publish(let model, _), .abandon(let model): s.current.removeValue(forKey: model)
            case .payload, .clear: break
            }
        }
    }

    func epoch(for model: String, generation: Int64) -> UInt64 {
        state.withLock { s in
            if let epoch = s.current[model], epoch.generation == generation { return epoch.identity }
            let epoch = ShadowMutationEpoch(generation: generation, identity: controller.nextEpoch())
            s.effects.append(.inherit(model, epoch))
            s.current[model] = epoch
            return epoch.identity
        }
    }

    var effects: [ShadowMutationEffect] { state.withLock { $0.effects } }
}
