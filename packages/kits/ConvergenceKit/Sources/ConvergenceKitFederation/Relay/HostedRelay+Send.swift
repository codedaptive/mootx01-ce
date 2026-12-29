// HostedRelay+Send.swift — ConvergenceKitFederation
//
// HostedRelay.send(to:message:): POST /v1/send/{recipientHex}.

import Foundation
import MootProductIdentity
import ConvergenceKit
import os

private let logger = Logger(
    subsystem: MootProductIdentity.Logging.subsystem,
    category: "ConvergenceKitFederation.HostedRelay"
)

extension HostedRelay {
    // MARK: Relay.send (spec §1.2 POST /v1/send/{recipientHex})

    /// Deliver a `SignedEnvelope` to a recipient's inbox on the relay server.
    ///
    /// `recipientKey` is hex-encoded (64 lowercase hex chars) as the URL path
    /// component per spec §1.2. The envelope is JSON-encoded in the request body.
    ///
    /// HTTP 409 (duplicate envelope, server-side dedup key (senderPublicKey, hlc))
    /// is treated as success — the envelope is already in the inbox (spec §3.2).
    ///
    /// - Throws: `SyncError.peerUnreachable` on 404 (recipient not registered).
    ///           `SyncError.authenticationFailed` on 401/403.
    ///           `SyncError.transportFailure` on network error or other 4xx/5xx.
    public func send(to recipient: Data, message: SignedEnvelope) throws {
        let hex = recipient.hex  // 64 lowercase hex chars (spec §1.2)
        let url = baseURL.appendingPathComponent("v1/send/\(hex)")

        let body = try {
            do {
                return try JSONEncoder().encode(message)
            } catch {
                throw SyncError.transportFailure(detail: "encode envelope: \(error)")
            }
        }()

        var headers = baseHeaders
        headers["Content-Type"] = "application/json"

        let req = RelayHTTPRequest(method: "POST", url: url, headers: headers, body: body)
        let resp: RelayHTTPResponse
        do {
            resp = try transport.execute(req)
        } catch {
            // Network-level failure (no response received). The durable outbox
            // retains the record for the next push() cycle.
            throw SyncError.transportFailure(detail: "network error: \(error.localizedDescription)")
        }

        if let syncError = mapStatusToError(resp.statusCode, body: resp.body, recipientIdentity: hex) {
            throw syncError
        }
        logger.debug("hosted-relay send: 202 accepted for recipient …\(hex.suffix(8), privacy: .public)")
    }
}
