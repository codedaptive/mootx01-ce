// FirstPartyAuthServer+Middleware.swift
import AriaMCPWire
import Foundation
import ServingLib

extension FirstPartyAuthServer {
    // MARK: Middleware

    /// Authenticate one request. Runs BEFORE any JSON parsing or dispatch.
    ///
    /// Order is deliberate and every step fails closed: shape first (method,
    /// target, content type), then credentials, then the session, then the MAC,
    /// and only then the replay window. The replay state is committed LAST —
    /// after the MAC verifies — because admitting a sequence on an unverified
    /// request would let an unauthenticated peer burn a legitimate client's
    /// sequence numbers and lock it out.
    ///
    /// - Returns: the verified sequence and body.
    public func authenticate(_ request: StrictHTTPRequest) throws -> FirstPartyAuthenticatedRequest {
        guard request.method == FirstPartyAuthProtocol.requestMethod else {
            throw FirstPartyAuthError.malformedRequest
        }
        // The target is compared whole, so a query string or fragment is a
        // different target and is refused rather than stripped.
        guard request.requestTarget == ServingProfile.mootx01.requestPath else {
            throw FirstPartyAuthError.malformedRequest
        }
        // Exactly one Content-Type, exactly the contracted media type, no
        // parameters. `application/json; charset=utf-8` is a different string
        // and a lane that normalizes it has two MAC inputs for one value.
        guard let contentType = request.singleValue(for: "content-type"),
              contentType.lowercased() == FirstPartyAuthProtocol.contentType else {
            throw FirstPartyAuthError.malformedRequest
        }

        // Each authentication header must appear exactly once. `singleValue`
        // returns nil for a duplicate, which is why the strict parser exists.
        guard let authorization = request.singleValue(for: FirstPartyAuthProtocol.authorizationHeader),
              let rawSequence = request.singleValue(for: ServingProfile.mootx01.sequenceHeader),
              let rawMAC = request.singleValue(for: ServingProfile.mootx01.requestMACHeader) else {
            throw FirstPartyAuthError.malformedCredentials
        }

        let scheme = ServingProfile.mootx01.authorizationScheme + " "
        guard authorization.hasPrefix(scheme) else { throw FirstPartyAuthError.malformedCredentials }
        guard let sessionIdentifier = FirstPartyAuthProtocol
            .base64URLDecode(String(authorization.dropFirst(scheme.count))),
            sessionIdentifier.count == FirstPartyAuthProtocol.sessionIdentifierByteCount else {
            throw FirstPartyAuthError.malformedCredentials
        }
        guard let sequence = FirstPartyAuthProtocol.parseSequenceHeader(rawSequence) else {
            throw FirstPartyAuthError.malformedCredentials
        }
        guard let presentedMAC = FirstPartyAuthProtocol.base64URLDecode(rawMAC),
              presentedMAC.count == FirstPartyAuthProtocol.macByteCount else {
            throw FirstPartyAuthError.malformedCredentials
        }

        let current = now()
        expireSessions(asOf: current)
        guard var session = sessions[sessionIdentifier] else {
            throw FirstPartyAuthError.unknownSession
        }
        guard current <= session.idleExpiry, current <= session.absoluteExpiry else {
            sessions.removeValue(forKey: sessionIdentifier)
            throw FirstPartyAuthError.sessionExpired
        }
        // A rotation or republication under this session invalidates it.
        guard session.credentialGeneration == rootProvider.credentialGeneration,
              session.descriptorGeneration == descriptor.descriptorGeneration else {
            sessions.removeValue(forKey: sessionIdentifier)
            throw FirstPartyAuthError.sessionExpired
        }
        guard !session.replay.isExhausted else {
            sessions.removeValue(forKey: sessionIdentifier)
            throw FirstPartyAuthError.sequenceExhausted
        }

        let expected = FirstPartyAuthProtocol.requestMAC(
            sessionKey: session.sessionKey,
            sessionIdentifier: sessionIdentifier,
            sequence: sequence,
            method: request.method,
            path: request.requestTarget,
            contentType: FirstPartyAuthProtocol.contentType,
            body: request.body,
            profile: .mootx01
        )
        guard FirstPartyAuthProtocol.constantTimeEquals(expected, presentedMAC) else {
            throw FirstPartyAuthError.badRequestMAC
        }

        // MAC verified — only now is the sequence allowed to change state.
        guard session.replay.admit(sequence) else {
            throw FirstPartyAuthError.replayedSequence
        }
        // Only an ACCEPTED request refreshes the idle deadline.
        session.idleExpiry = current + FirstPartyAuthProtocol.sessionIdleTimeout
        sessions[sessionIdentifier] = session

        return FirstPartyAuthenticatedRequest(
            sessionIdentifier: sessionIdentifier,
            sequence: sequence,
            body: request.body,
            restrictsRecallToExportable: session.restrictsRecallToExportable
        )
    }

    /// Permanently narrow a verified session. The authenticated record is an
    /// unforgeable input: callers cannot name an arbitrary session.
    public func restrictRecallToExportable(
        authenticated: FirstPartyAuthenticatedRequest
    ) -> Bool {
        guard var session = sessions[authenticated.sessionIdentifier] else { return false }
        session.restrictsRecallToExportable = true
        sessions[authenticated.sessionIdentifier] = session
        return true
    }

    /// Compute the response MAC for an authenticated exchange.
    ///
    /// Every response on this lane is authenticated, including empty 204
    /// acknowledgements and error bodies emitted after authenticated dispatch.
    /// An unauthenticated "nothing happened" is as useful to an attacker as a
    /// forged result.
    public func sealResponse(
        sessionIdentifier: [UInt8],
        sequence: UInt64,
        status: UInt16,
        contentType: String,
        body: Data
    ) -> [UInt8]? {
        guard let session = sessions[sessionIdentifier] else { return nil }
        return FirstPartyAuthProtocol.responseMAC(
            sessionKey: session.sessionKey,
            sessionIdentifier: sessionIdentifier,
            sequence: sequence,
            status: status,
            contentType: contentType,
            body: body,
            profile: .mootx01
        )
    }
}
