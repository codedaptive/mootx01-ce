// HTTPServer+FirstPartyHandshake.swift

import Foundation
import LoopbackHTTP
import ServingLib

extension HTTPServer {
    /// Handshake step 1.
    static func firstPartyChallenge(
        _ request: StrictHTTPRequest, auth: FirstPartyAuthServer
    ) async -> HTTPResponse {
        guard let contentType = request.singleValue(for: "content-type"),
              FirstPartyAuthProtocol.isExactContentType(contentType) else {
            return firstPartyError(status: 415, code: "unsupported_media_type")
        }
        // The server reads this BEFORE any proof exists, so it is the most
        // exposed decode on the daemon side. Same strict shape the client
        // applies to responses: exact key set, no duplicates, size-capped.
        guard let object = FirstPartyAuthProtocol.strictJSONObject(
                  request.body, expected: ["clientNonce", "descriptorDigest"]
              ),
              let nonceRaw = object["clientNonce"] as? String,
              let digestRaw = object["descriptorDigest"] as? String,
              let clientNonce = FirstPartyAuthProtocol.base64URLDecode(nonceRaw),
              let digest = FirstPartyAuthProtocol.base64URLDecode(digestRaw),
              clientNonce.count == FirstPartyAuthProtocol.nonceByteCount,
              digest.count == FirstPartyAuthProtocol.macByteCount else {
            return firstPartyError(status: 400, code: "bad_request")
        }
        do {
            let issued = try await auth.challenge(clientNonce: clientNonce, descriptorDigest: digest)
            let payload: [String: Any] = [
                "sessionIdentifier": FirstPartyAuthProtocol.base64URLEncode(issued.sessionIdentifier),
                "serverNonce": FirstPartyAuthProtocol.base64URLEncode(issued.serverNonce),
                "issuedAt": issued.issuedAt,
                "idleExpiry": issued.idleExpiry,
                "absoluteExpiry": issued.absoluteExpiry,
                "serverProof": FirstPartyAuthProtocol.base64URLEncode(issued.serverProof),
            ]
            guard let body = try? JSONSerialization.data(withJSONObject: payload, options: [.sortedKeys]) else {
                return firstPartyError(status: 500, code: "internal_error")
            }
            return .json(status: 200, body: body)
        } catch {
            return firstPartyError(status: 401, code: "unauthorized")
        }
    }

    /// Handshake step 2.
    static func firstPartyEstablish(
        _ request: StrictHTTPRequest, auth: FirstPartyAuthServer
    ) async -> HTTPResponse {
        guard let contentType = request.singleValue(for: "content-type"),
              FirstPartyAuthProtocol.isExactContentType(contentType) else {
            return firstPartyError(status: 415, code: "unsupported_media_type")
        }
        guard let object = FirstPartyAuthProtocol.strictJSONObject(
                  request.body, expected: ["sessionIdentifier", "clientProof"]
              ),
              let sessionRaw = object["sessionIdentifier"] as? String,
              let proofRaw = object["clientProof"] as? String,
              let sessionIdentifier = FirstPartyAuthProtocol.base64URLDecode(sessionRaw),
              let clientProof = FirstPartyAuthProtocol.base64URLDecode(proofRaw),
              sessionIdentifier.count == FirstPartyAuthProtocol.sessionIdentifierByteCount,
              clientProof.count == FirstPartyAuthProtocol.macByteCount else {
            return firstPartyError(status: 400, code: "bad_request")
        }
        do {
            let proof = try await auth.establish(
                sessionIdentifier: sessionIdentifier, clientProof: clientProof
            )
            let payload = ["establishmentProof": FirstPartyAuthProtocol.base64URLEncode(proof)]
            guard let body = try? JSONSerialization.data(withJSONObject: payload, options: [.sortedKeys]) else {
                return firstPartyError(status: 500, code: "internal_error")
            }
            return .json(status: 200, body: body)
        } catch {
            return firstPartyError(status: 401, code: "unauthorized")
        }
    }
}
