// HostedRelay+Register.swift — ConvergenceKitFederation
//
// HostedRelay.register(publicKey:): POST /v1/register.

import Foundation
import MootProductIdentity
import os

private let logger = Logger(
    subsystem: MootProductIdentity.Logging.subsystem,
    category: "ConvergenceKitFederation.HostedRelay"
)

// MARK: - Wire types (private to register)

/// POST /v1/register request body.
private struct RegisterBody: Encodable {
    /// 32-byte Ed25519 public key, base64url per §1.2. Swift Data encodes as
    /// standard base64 (RFC 4648 §4); the server spec accepts both variants.
    let publicKey: Data
}

/// POST /v1/register 200 response.
private struct RegisterResponse: Decodable {
    let registered: Bool
}

extension HostedRelay {
    // MARK: Registration (spec §1.2 POST /v1/register)

    /// Register a public key with the relay server (POST /v1/register).
    ///
    /// Nothing in the engine calls this method; a caller registers its key by
    /// calling it directly. Re-registering the same key has no effect on the
    /// server (spec §1.2).
    ///
    /// - Parameter publicKey: 32-byte Ed25519 verifying key.
    /// - Throws: `SyncError.authenticationFailed` on 401/403,
    ///           `SyncError.peerUnreachable` on 404,
    ///           `SyncError.transportFailure` on any other status except 200, 202
    ///           and 409 (which succeed). A network error from the transport is not
    ///           converted; it propagates as thrown.
    public func register(publicKey: Data) throws {
        let url = baseURL.appendingPathComponent("v1/register")
        let body = try JSONEncoder().encode(RegisterBody(publicKey: publicKey))

        var headers = baseHeaders
        headers["Content-Type"] = "application/json"

        let req = RelayHTTPRequest(method: "POST", url: url, headers: headers, body: body)
        let resp = try transport.execute(req)

        if let error = mapStatusToError(resp.statusCode, body: resp.body, recipientIdentity: "") {
            throw error
        }
        // Decode register response for a conformance sanity check.
        if let decoded = try? JSONDecoder().decode(RegisterResponse.self, from: resp.body),
           !decoded.registered {
            logger.warning("hosted-relay register: server returned registered=false for \(publicKey.prefix(4).hex, privacy: .public)…")
        }
        logger.debug("hosted-relay: registered public key \(publicKey.prefix(4).hex, privacy: .public)…")
    }
}
