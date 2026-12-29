// SendRecordingRelay: a relay that records sends and fails chosen recipients.

import Foundation
import ConvergenceKitFederation

/// Relay conformer that records accepted payloads and can fail selected recipients.
/// Delivers nothing, so a test can count what the outbox actually sent.
final class SendRecordingRelay: Relay, @unchecked Sendable {
    private let lock = NSLock()
    private var sent: [Data] = []
    private var attempted: [Data] = []
    private var failingRecipients: Set<Data> = []

    func send(to recipient: Data, message: SignedEnvelope) throws {
        lock.lock()
        defer { lock.unlock() }
        attempted.append(recipient)
        if failingRecipients.contains(recipient) { throw ThrowingRelay.SendFailure() }
        sent.append(message.payload)
    }

    /// Configure recipient-specific failures before pushing.
    func failSends(to recipients: Set<Data>) {
        lock.lock()
        defer { lock.unlock() }
        failingRecipients = recipients
    }

    /// Recipients of all send attempts, including failed attempts.
    var attemptedRecipients: [Data] {
        lock.lock()
        defer { lock.unlock() }
        return attempted
    }

    func drain(for recipient: Data) -> [SignedEnvelope] { [] }

    /// The payload of every accepted envelope so far, in send order.
    var sentPayloads: [Data] {
        lock.lock()
        defer { lock.unlock() }
        return sent
    }
}
