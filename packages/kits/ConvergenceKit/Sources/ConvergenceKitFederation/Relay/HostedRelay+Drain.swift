// HostedRelay+Drain.swift — ConvergenceKitFederation
//
// HostedRelay.drain(for:): GET /v1/inbox/{recipientHex} with the per-recipient cursor.

import Foundation
import MootProductIdentity
import ConvergenceKit
import os

private let logger = Logger(
    subsystem: MootProductIdentity.Logging.subsystem,
    category: "ConvergenceKitFederation.HostedRelay"
)

// MARK: - Wire types (private to drain)

/// One item in the GET /v1/inbox/{hex} response envelope array.
/// Includes a server-assigned seqno wrapping the SignedEnvelope fields.
private struct InboxItem: Decodable {
    let seqno: UInt64
    // SignedEnvelope fields inline (not nested) per spec §1.2 inbox response.
    let senderPublicKey: Data
    let payloadKind: PayloadKind
    let payload: Data
    let signature: Data
    let hlc: PackedHLC

    /// Reconstitute the SignedEnvelope (drops the server-assigned seqno).
    var envelope: SignedEnvelope {
        SignedEnvelope(
            senderPublicKey: senderPublicKey,
            payloadKind: payloadKind,
            payload: payload,
            signature: signature,
            hlc: hlc
        )
    }
}

/// GET /v1/inbox/{hex} 200 response.
private struct InboxResponse: Decodable {
    let envelopes: [InboxItem]
    /// Highest seqno in this response. The caller stores this as the next
    /// `after` cursor. Null when `envelopes` is empty and no prior cursor exists.
    let nextAfter: UInt64?
}

extension HostedRelay {
    // MARK: Relay.drain (spec §1.2 GET /v1/inbox/{recipientHex})

    /// Poll the local estate's inbox from the relay server.
    ///
    /// Each call GETs `/v1/inbox/{recipientHex}?after={cursor}` where
    /// `cursor` is the highest `seqno` seen in the previous poll (starts at 0).
    /// The server returns only envelopes with `seqno > cursor` (spec §1.2).
    ///
    /// On any error (network failure, HTTP error), logs and returns `[]` so
    /// the engine's pull cycle degrades gracefully. The at-least-once guarantee
    /// is preserved because the server retains envelopes in the retention window
    /// and the client will retry on the next poll cycle (spec §3.3).
    ///
    /// The `Relay` protocol makes `drain` non-throwing, so this method makes the
    /// HTTP call synchronously through the injected transport.
    public func drain(for recipient: Data) -> [SignedEnvelope] {
        let hex = recipient.hex
        let cursor: UInt64
        lock.lock()
        cursor = cursors[recipient] ?? 0
        lock.unlock()

        // Build URL: /v1/inbox/{hex}?after={cursor}
        // When cursor == 0, spec says "after=0" is equivalent to omitting after
        // (returns all retained envelopes). We always include it for consistency.
        var components = URLComponents(
            url: baseURL.appendingPathComponent("v1/inbox/\(hex)"),
            resolvingAgainstBaseURL: false
        )
        components?.queryItems = [URLQueryItem(name: "after", value: String(cursor))]
        guard let url = components?.url else {
            logger.error("hosted-relay drain: could not construct inbox URL for \(hex.suffix(8), privacy: .public)")
            return []
        }

        let req = RelayHTTPRequest(method: "GET", url: url, headers: baseHeaders)
        let resp: RelayHTTPResponse
        do {
            resp = try transport.execute(req)
        } catch {
            logger.warning("hosted-relay drain: network error for \(hex.suffix(8), privacy: .public): \(error.localizedDescription, privacy: .public)")
            return []
        }

        guard resp.statusCode == 200 else {
            logger.warning("hosted-relay drain: HTTP \(resp.statusCode) for inbox \(hex.suffix(8), privacy: .public)")
            return []
        }

        let decoded: InboxResponse
        do {
            decoded = try JSONDecoder().decode(InboxResponse.self, from: resp.body)
        } catch {
            logger.error("hosted-relay drain: decode inbox response failed: \(error.localizedDescription, privacy: .public)")
            return []
        }

        // Advance the cursor to the highest seqno we received.
        // nextAfter == nil when the inbox is empty and cursor was 0.
        if let nextAfter = decoded.nextAfter {
            lock.lock()
            cursors[recipient] = nextAfter
            lock.unlock()
        }

        let envelopes = decoded.envelopes.map(\.envelope)
        if !envelopes.isEmpty {
            logger.debug("hosted-relay drain: \(envelopes.count) envelope(s) for …\(hex.suffix(8), privacy: .public), cursor now \(decoded.nextAfter ?? cursor)")
        }
        return envelopes
    }
}
