// ThrowingRelay: a relay whose every send throws.

import Foundation
import ConvergenceKitFederation

/// Relay conformer that throws on every send. Models a hosted relay failure
/// (e.g. network error) to verify retain-on-failure contract (DUR-2).
///
/// drain() always returns [] — no envelopes ever reach the recipient when
/// this relay is in use, so pull() on the paired engine finds nothing.
final class ThrowingRelay: Relay, @unchecked Sendable {
    struct SendFailure: Error {}
    func send(to recipient: Data, message: SignedEnvelope) throws {
        throw SendFailure()
    }
    func drain(for recipient: Data) -> [SignedEnvelope] { [] }
}
