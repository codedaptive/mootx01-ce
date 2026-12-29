// ClosableLANTransport.swift — ConvergenceKitFederationTests
//
// In-memory LANRelayTransport whose channel can be closed; shared by the LANRelay suites.

import Foundation
import Testing
import ConvergenceKit
import ConvergenceKitFederation
import ConvergenceKitFederationTestSupport
import PersistenceKit
import PersistenceKitInMemory

final class ClosableLANTransport: LANRelayTransport, @unchecked Sendable {
    private let lock = NSLock()
    private var closed = false
    private var inboxes: [Data: [SignedEnvelope]] = [:]

    var isClosed: Bool { lock.withLock { closed } }

    func close() { lock.withLock { closed = true } }

    func send(to peerPublicKey: Data, message: SignedEnvelope) throws {
        try lock.withLock {
            guard !closed else { throw SyncError.peerUnreachable(identity: "closed") }
            inboxes[peerPublicKey, default: []].append(message)
        }
    }

    func drain(for recipientPublicKey: Data) -> [SignedEnvelope] {
        lock.withLock { inboxes.removeValue(forKey: recipientPublicKey) ?? [] }
    }

    func inboxCount(for key: Data) -> Int {
        lock.withLock { inboxes[key]?.count ?? 0 }
    }
}
