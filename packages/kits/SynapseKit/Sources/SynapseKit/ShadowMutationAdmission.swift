// ShadowMutationAdmission.swift
//
// Admission for the shadow mutation boundary: ordinary operations and one
// exclusive session per Storage identity, plus the epoch counter sessions draw
// byte-accounting identities from.

import PersistenceKit
import Synchronization

/// Admission is shared by every vector and claims handle on one Storage identity.
final class ShadowMutationAdmission: Sendable {
    static let busyDetail = "vector store is inside a shadow mutation transaction"
    private struct State {
        var ordinary = 0
        var session: ShadowMutationSession?
        var epoch: UInt64 = 0
    }
    private struct WeakEntry {
        weak var controller: ShadowMutationAdmission?
    }
    private static let registry = Mutex<[ObjectIdentifier: WeakEntry]>([:])
    private let state = Mutex(State())

    static func shared(for storage: any Storage) -> ShadowMutationAdmission? {
        guard type(of: storage) is AnyObject.Type else { return nil }
        let identity = ObjectIdentifier(storage as AnyObject)
        return registry.withLock { entries in
            if let controller = entries[identity]?.controller { return controller }
            entries = entries.filter { $0.value.controller != nil }
            let controller = ShadowMutationAdmission()
            entries[identity] = WeakEntry(controller: controller)
            return controller
        }
    }

    func enterOrdinary() throws {
        try state.withLock {
            guard $0.session == nil else { throw SynapseKitError.storeUnavailable(Self.busyDetail) }
            $0.ordinary += 1
        }
    }

    func leaveOrdinary() {
        state.withLock { $0.ordinary -= 1 }
    }

    func checkAvailable() throws {
        try state.withLock {
            guard $0.ordinary == 0, $0.session == nil else {
                throw SynapseKitError.storeUnavailable(Self.busyDetail)
            }
        }
    }

    func enterExclusive(_ session: ShadowMutationSession) throws {
        try state.withLock {
            guard $0.ordinary == 0, $0.session == nil else {
                throw SynapseKitError.storeUnavailable(Self.busyDetail)
            }
            $0.session = session
        }
    }

    func leaveExclusive(_ session: ShadowMutationSession) {
        state.withLock { if $0.session === session { $0.session = nil } }
    }

    var isExclusive: Bool { state.withLock { $0.session != nil } }

    func nextEpoch() -> UInt64 {
        state.withLock { $0.epoch &+= 1; return $0.epoch }
    }
}
