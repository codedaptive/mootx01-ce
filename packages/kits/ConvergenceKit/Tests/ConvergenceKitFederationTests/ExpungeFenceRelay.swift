// ExpungeFenceRelay.swift: the recording relay of the expunge fence tests, with a per-recipient inbox and send failures.

import Foundation
@testable import ConvergenceKitFederation

/// Records every envelope handed to it with its recipient. Drain delivers the envelopes to the
/// recipient's inbox, so a peer can pull what the sender pushed.
final class ExpungeFenceRelay: Relay, @unchecked Sendable {
    struct Sent: Sendable {
        let recipient: Data
        let envelope: SignedEnvelope
    }

    private let lock = NSLock()
    private var sent: [Sent] = []
    private var inbox: [Data: [SignedEnvelope]] = [:]
    private var failures = Set<Data>()
    private var attempted: [Sent] = []

    func failSends(to recipients: Set<Data>) {
        lock.lock(); defer { lock.unlock() }
        failures = recipients
    }

    var attempts: [Sent] {
        lock.lock(); defer { lock.unlock() }
        return attempted
    }

    func send(to recipient: Data, message: SignedEnvelope) throws {
        lock.lock()
        defer { lock.unlock() }
        attempted.append(Sent(recipient: recipient, envelope: message))
        if failures.contains(recipient) { throw ThrowingRelay.SendFailure() }
        sent.append(Sent(recipient: recipient, envelope: message))
        inbox[recipient, default: []].append(message)
    }

    func drain(for recipient: Data) -> [SignedEnvelope] {
        lock.lock()
        defer { lock.unlock() }
        let messages = inbox[recipient] ?? []
        inbox[recipient] = []
        return messages
    }

    var sentCount: Int {
        lock.lock()
        defer { lock.unlock() }
        return sent.count
    }

    var sentEnvelopes: [Sent] {
        lock.lock()
        defer { lock.unlock() }
        return sent
    }
}
