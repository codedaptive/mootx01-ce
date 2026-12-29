// LANRelay+CloseChannel.swift — ConvergenceKitFederation
//
// LANRelay.closeChannel(): the session-end close of the transport channel.

import MootProductIdentity
import os

private let logger = Logger(
    subsystem: MootProductIdentity.Logging.subsystem,
    category: "ConvergenceKitFederation.LANRelay"
)

extension LANRelay {
    // MARK: Session-end channel close

    /// Close the underlying transport channel.
    ///
    /// SESSION-END INVARIANT: `DaemonFederationService.endSession()`
    /// calls this BEFORE calling `engine.disable()`. The ordering is load-bearing:
    ///
    ///   After `closeChannel()` returns, any subsequent `transport.send()` throws
    ///   (peerUnreachable or transportFailure). The engine's push() cycle sees the
    ///   throw and retains the outbox entry — it is NOT delivered post-session.
    ///   `engine.disable()` then cancels observer tasks and stops new outbox writes.
    ///
    ///   If the order were reversed (disable first, close second), a push() racing
    ///   on the actor queue could drain the outbox into the still-open channel
    ///   between disable and close, delivering envelopes after the session closed.
    ///   Channel-close-first eliminates the race: any such push() gets a transport
    ///   error and retains entries.
    ///
    /// The durable _fed_outbox entries are NOT discarded on session end; they
    /// persist for delivery in the next session to the same peer.
    public func closeChannel() {
        transport.close()
        logger.debug("lan-relay: channel closed — subsequent sends will fail")
    }
}
