// HTTPServer+Sealed.swift

import LoopbackHTTP
import ServingLib

extension HTTPServer {
    /// Stamp the response MAC onto an outgoing first-party response.
    ///
    /// The MAC covers the status, the content type, and the exact body, bound to
    /// the request's sequence — so a response cannot be replayed as the answer
    /// to a different request, and a 200 cannot be downgraded to a 401 in
    /// flight.
    static func sealed(
        auth: FirstPartyAuthServer,
        authenticated: FirstPartyAuthenticatedRequest,
        response: HTTPResponse
    ) async -> HTTPResponse {
        var out = response
        // Case-insensitive lookup. HTTP field names are case-insensitive and
        // `HTTPResponse` stores them in a plain dictionary, so a response built
        // with "content-type" rather than "Content-Type" would MAC an empty
        // content type here while the client verified against the real one — a
        // spurious authentication failure that would be extremely hard to read
        // from the outside.
        let contentType = out.headers.first { $0.key.lowercased() == "content-type" }?.value ?? ""
        guard let mac = await auth.sealResponse(
            sessionIdentifier: authenticated.sessionIdentifier,
            sequence: authenticated.sequence,
            status: UInt16(out.status),
            contentType: contentType,
            body: out.body
        ) else {
            // The session vanished between authentication and sealing (an
            // expiry or a revocation). An unMACed body must never leave this
            // lane, so the request fails rather than answering in the clear.
            return firstPartyError(status: 401, code: "unauthorized")
        }
        out.headers[ServingProfile.mootx01.responseMACHeaderWireName] = FirstPartyAuthProtocol.base64URLEncode(mac)
        return out
    }
}
